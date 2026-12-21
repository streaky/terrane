#include <Arduino_LED_Matrix.h>

struct Frame {
    uint32_t words[3];
};

extern "C" uint8_t terrane_level(uint8_t pattern);
extern "C" uint8_t terrane_advance(uint8_t pattern);
extern "C" uint8_t terrane_glyph(uint8_t code, uint8_t offset);
extern "C" Frame terrane_scroll(Frame frame, uint8_t column);

ArduinoLEDMatrix matrix;
bool matrixReady;
Frame frame = {};
uint8_t pattern = 0b10100000;  // Two short flashes per cycle.
uint32_t lastBeat;
uint32_t lastColumn;
char message[64 + 2];  // Two trailing spaces scroll the last glyph off screen.
size_t messageLength;
size_t position;

void startMessage(const char *text, size_t length) {
    memcpy(message, text, length);
    message[length] = message[length + 1] = ' ';
    messageLength = length + 2;
    position = 0;
    frame = {};
    matrix.clear();
    lastColumn = millis();
}

void beat() {
    lastBeat = millis();
    digitalWrite(LED_BUILTIN, terrane_level(pattern) ? HIGH : LOW);
    pattern = terrane_advance(pattern);
}

// Commands are newline-delimited. Binary replies have a fixed size per command.
int nibble(char digit) {
    if (digit >= '0' && digit <= '9') return digit - '0';
    if (digit >= 'a' && digit <= 'f') return digit - 'a' + 10;
    return -1;
}

bool command(const char *line, size_t size) {
    if (size == 0) return false;
    if (line[0] == 'P' && size == 3) {
        int high = nibble(line[1]), low = nibble(line[2]);
        if (high < 0 || low < 0) return false;
        pattern = high * 16 + low;
        beat();
        const uint8_t reply[] = {pattern, static_cast<uint8_t>(digitalRead(LED_BUILTIN))};
        Serial.write(reply, sizeof(reply));
        return true;
    }
    if (!matrixReady) return false;
    if (line[0] == 'F' && size == 1) {
        // Read the actual scan buffer used by the Renesas 1.6.0 timer interrupt.
        Serial.write(framebuffer, sizeof(framebuffer));
        return true;
    }
    if (line[0] == 'M' && size > 1) {
        startMessage(line + 1, size - 1);
    } else if (line[0] == 'D' && size == 25) {
        Frame image = {};
        for (int i = 1; i < 25; i += 2) {
            int high = nibble(line[i]), low = nibble(line[i + 1]);
            if (high < 0 || low < 0) return false;
            image = terrane_scroll(image, high * 16 + low);
        }
        messageLength = 0;
        matrix.loadFrame(image.words);
    } else {
        return false;
    }
    Serial.write('+');
    return true;
}

void receive(char input) {
    static char line[1 + 64];
    static size_t size = 0;
    if (input == '\n') {
        if (size > sizeof(line) || !command(line, size)) Serial.write('-');
        size = 0;
    } else if (size < sizeof(line)) {
        line[size++] = input;
    } else {
        size = sizeof(line) + 1;  // Discard the whole overlong line.
    }
}

void setup() {
    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(115200);
    matrixReady = matrix.begin();
    if (matrixReady) {
        const char greeting[] = "TERRANE *";
        startMessage(greeting, sizeof(greeting) - 1);
    }
}

void loop() {
    // Never block either animation waiting for a complete serial command.
    const int input = Serial.read();
    if (input >= 0) receive(static_cast<char>(input));
    const uint32_t now = millis();
    if (now - lastBeat >= 150) beat();
    if (messageLength && now - lastColumn >= 90) {
        lastColumn = now;
        uint8_t column = terrane_glyph(message[position / 6], position % 6);
        frame = terrane_scroll(frame, column);
        matrix.loadFrame(frame.words);
        position = (position + 1) % (messageLength * 6);
    }
}
