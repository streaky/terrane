extern "C" uint8_t terrane_level(uint8_t pattern);
extern "C" uint8_t terrane_advance(uint8_t pattern);

void setup() {
    pinMode(LED_BUILTIN, OUTPUT);
    Serial.begin(115200);
}

void loop() {
    static uint8_t pattern = 0b10100000;  // Two short flashes per cycle.
    static uint32_t lastBeat = 0;
    const int input = Serial.read();
    const uint32_t now = millis();
    if (input < 0 && now - lastBeat < 150) {
        return;
    }
    lastBeat = now;
    if (input >= 0) {
        pattern = static_cast<uint8_t>(input);
    }

    digitalWrite(LED_BUILTIN, terrane_level(pattern) ? HIGH : LOW);
    pattern = terrane_advance(pattern);
    if (input >= 0) {
        const uint8_t reply[] = {pattern, static_cast<uint8_t>(digitalRead(LED_BUILTIN))};
        Serial.write(reply, sizeof(reply));
    }
}
