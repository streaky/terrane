// Original C control: one event loop drives both ends of each loopback exchange.
#include "../../../../benchmark.h"
#include <arpa/inet.h>
#include <event2/buffer.h>
#include <event2/event.h>
#include <event2/http.h>
#include <inttypes.h>
#include <sys/socket.h>
#include <yyjson.h>

static const char host[] = "127.0.0.1";

struct batch {
    struct event_base *loop;
    size_t pending;
    uint64_t sum;
};

struct client {
    struct batch *batch;
    size_t expected;
};

static void fail(const char *message) {
    fprintf(stderr, "HTTP benchmark: %s\n", message);
    exit(EXIT_FAILURE);
}

static void log_event(int severity, const char *message) {
    // A retried accept can delay the burst without changing the final checksum.
    if (severity >= EVENT_LOG_WARN) {
        fail(message);
    }
    fprintf(stderr, "libevent: %s\n", message);
}

static yyjson_doc *read_body(struct evhttp_request *request) {
    struct evbuffer *body = evhttp_request_get_input_buffer(request);
    return yyjson_read((const char *)evbuffer_pullup(body, -1), evbuffer_get_length(body), 0);
}

static void handle_post(struct evhttp_request *request, void *context) {
    yyjson_doc *doc = read_body(request);
    yyjson_val *value = yyjson_obj_get(yyjson_doc_get_root(doc), "value");
    if (!yyjson_is_uint(value)) {
        yyjson_doc_free(doc);
        evhttp_send_error(request, HTTP_BADREQUEST, NULL);
        return;
    }

    // send_reply drains the buffer before the next handler can run.
    struct evbuffer *reply = context;
    if (evbuffer_add_printf(reply, "%" PRIu64, yyjson_get_uint(value)) < 0) {
        fail("cannot format reply");
    }
    yyjson_doc_free(doc);
    evhttp_send_reply(request, HTTP_OK, "OK", reply);
}

static uint16_t start_server(struct evhttp *server, struct evbuffer *reply) {
    evhttp_set_allowed_methods(server, EVHTTP_REQ_POST);
    evhttp_set_max_headers_size(server, 4096);
    evhttp_set_max_body_size(server, 4096);
    evhttp_set_default_content_type(server, "text/plain");
    if (evhttp_set_cb(server, "/api", handle_post, reply) != 0) {
        fail("cannot register /api");
    }
    struct evhttp_bound_socket *bound = evhttp_bind_socket_with_handle(server, host, 0);
    if (!bound) {
        fail("cannot bind loopback server");
    }
    // Update the listener backlog before launching the burst, as in the Go lane.
    int fd = evhttp_bound_socket_get_fd(bound);
    struct sockaddr_in address;
    socklen_t length = sizeof(address);
    if (listen(fd, 1024) < 0 || getsockname(fd, (struct sockaddr *)&address, &length) < 0) {
        fail("cannot configure loopback listener");
    }
    return ntohs(address.sin_port);
}

static void collect_reply(struct evhttp_request *response, void *context) {
    struct client *client = context;
    if (!response || evhttp_request_get_response_code(response) != HTTP_OK) {
        fail("request failed");
    }
    yyjson_doc *doc = read_body(response);
    yyjson_val *value = yyjson_doc_get_root(doc);
    if (!yyjson_is_uint(value) || yyjson_get_uint(value) != client->expected) {
        fail("unexpected decimal reply");
    }
    struct batch *batch = client->batch;
    batch->sum += yyjson_get_uint(value);
    yyjson_doc_free(doc);
    if (--batch->pending == 0) {
        event_base_loopbreak(batch->loop);
    }
}

static void post(struct client *client, uint16_t port, const char *authority) {
    struct evhttp_connection *connection = evhttp_connection_base_new(
        client->batch->loop, NULL, host, port);
    struct evhttp_request *request = evhttp_request_new(collect_reply, client);
    if (!connection || !request) {
        fail("cannot allocate HTTP client");
    }
    evhttp_connection_set_timeout(connection, 10);
    struct evkeyvalq *headers = evhttp_request_get_output_headers(request);
    struct evbuffer *body = evhttp_request_get_output_buffer(request);
    if (evhttp_add_header(headers, "Host", authority) != 0 ||
        evhttp_add_header(headers, "Connection", "close") != 0 ||
        evhttp_add_header(headers, "Content-Type", "application/json") != 0 ||
        evbuffer_add_printf(body, "{\"value\":%zu}", client->expected) < 0 ||
        evhttp_make_request(connection, request, EVHTTP_REQ_POST, "/api") != 0) {
        fail("cannot queue POST /api");
    }
    evhttp_connection_free_on_completion(connection);
}

int main(int argc, char **argv) {
    size_t count = benchmark_size(argc, argv);
    event_set_log_callback(log_event);
    struct batch batch = {.loop = event_base_new(), .pending = count};
    if (!batch.loop) {
        fail("cannot create event loop");
    }
    struct evhttp *server = evhttp_new(batch.loop);
    struct evbuffer *reply = evbuffer_new();
    struct client *clients = calloc(count, sizeof(*clients));
    if (!server || !reply || !clients) {
        fail("cannot allocate benchmark state");
    }
    uint16_t port = start_server(server, reply);
    char authority[sizeof("127.0.0.1:65535")];
    snprintf(authority, sizeof(authority), "%s:%u", host, (unsigned)port);

    // Queue every independent connection before waiting for any response.
    for (size_t i = 0; i < count; i++) {
        clients[i] = (struct client){.batch = &batch, .expected = i + 1};
        post(&clients[i], port, authority);
    }
    if (event_base_dispatch(batch.loop) != 0 || batch.pending != 0) {
        fail("incomplete batch");
    }
    evhttp_free(server);
    evbuffer_free(reply);
    event_base_free(batch.loop);
    free(clients);
    printf("%" PRIu64 "\n", batch.sum);
    return 0;
}
