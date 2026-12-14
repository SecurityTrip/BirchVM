package store

import dev.birchvm.hardware.Time
import dev.birchvm.io.Settings

// Reserve slot 15 for the Hardware example.
fun main() {
    val settings = Settings()
    settings.write(15, 42)
    Time.sleep(1000)
}
