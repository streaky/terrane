use std::sync::Arc;
use std::task::{Context, Poll};
use terrane_language_server::Backend;
use tokio::io::{stdin, stdout};
use tokio::sync::Semaphore;
use tower_lsp_server::jsonrpc::{Error, ErrorCode, Request, Response};
use tower_lsp_server::{ExitedError, LspService, Server};
use tower_service::Service;

const REQUESTS: usize = 32;
const PROBES: usize = 4;

// Tower counts suspended requests against the same limit as cancellation.
// Never wait for capacity in poll_ready: that would stop reading stdin.
struct Dispatch {
    service: LspService<Backend>,
    requests: Arc<Semaphore>,
    probes: Arc<Semaphore>,
}

impl Service<Request> for Dispatch {
    type Response = Option<Response>;
    type Error = ExitedError;
    type Future = <LspService<Backend> as Service<Request>>::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let Some(id) = request.id() else {
            return self.service.call(request);
        };
        if matches!(
            request.method(),
            "initialize" | "shutdown" | "terrane/analysisStatus"
        ) {
            return self.service.call(request);
        }
        let permit = self.requests.clone().try_acquire_owned().or_else(|error| {
            if request.method() == "terrane/batchQuery"
                && request.params().is_some_and(|params| params["waitMs"] == 0)
            {
                self.probes.clone().try_acquire_owned()
            } else {
                Err(error)
            }
        });
        let Ok(permit) = permit else {
            let error = Error {
                code: ErrorCode::ServerError(-32000),
                message: "Server busy; retry after outstanding requests finish".into(),
                data: None,
            };
            let response = Response::from_error(id.clone(), error);
            return Box::pin(async move { Ok(Some(response)) });
        };
        let response = self.service.call(request);
        Box::pin(async move {
            let _permit = permit;
            response.await
        })
    }
}

#[tokio::main]
async fn main() {
    let (service, socket) = LspService::build(Backend::new)
        .custom_method("terrane/generatedRust", Backend::generated_rust)
        .custom_method("terrane/analysisStatus", Backend::analysis_status)
        .custom_method("terrane/batchQuery", Backend::batch_query)
        .custom_method("terrane/explainOwnership", Backend::explain_ownership)
        .custom_method("terrane/changeImpact", Backend::change_impact)
        .finish();
    // Keep one slot free for control traffic even when hot probes are busy.
    Server::new(stdin(), stdout(), socket)
        .concurrency_level(REQUESTS + PROBES + 1)
        .serve(Dispatch {
            service,
            requests: Arc::new(Semaphore::new(REQUESTS)),
            probes: Arc::new(Semaphore::new(PROBES)),
        })
        .await;
}
