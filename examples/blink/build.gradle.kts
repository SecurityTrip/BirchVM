import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm")
}

repositories { mavenCentral() }

kotlin {
    jvmToolchain(21)
    sourceSets.main { kotlin.srcDir("../../sdk/hardware-api/src/main/kotlin") }
    compilerOptions.jvmTarget.set(JvmTarget.JVM_1_8)
}
java {
    sourceCompatibility = JavaVersion.VERSION_1_8
    targetCompatibility = JavaVersion.VERSION_1_8
}
sourceSets.main { java.srcDir("../../sdk/hardware-api/src/main/java") }
tasks.compileJava { options.release.set(8) }

// These short host builds also run on volumes without hard-link support.
tasks.withType<Exec>().configureEach {
    environment("CARGO_INCREMENTAL", "0")
}

val image = layout.buildDirectory.file("Blink.bvm")
val pack = tasks.register<Exec>("pack") {
    dependsOn("classes")
    workingDir = rootDir
    commandLine("cargo", "run", "--quiet", "--locked", "--", "build",
        layout.buildDirectory.file("classes/kotlin/main/BlinkKt.class").get().asFile,
        "--method", "main", "--output", image.get().asFile)
}

tasks.register<Exec>("simulate") {
    dependsOn(pack)
    workingDir = rootDir
    commandLine("cargo", "run", "--quiet", "--locked", "--", "simulate", image.get().asFile)
}

val selectedApp = providers.gradleProperty("app").getOrElse("MyBlink")
val entryClass = when (selectedApp) {
    "MyBlink" -> "mine/MyBlinkKt.class"
    "Fade" -> "fade/FadeKt.class"
    "Calls" -> "calls/CallsKt.class"
    "Hardware" -> "hardware/HardwareKt.class"
    "Store" -> "store/StoreKt.class"
    "Buses" -> "buses/BusesKt.class"
    "Console" -> "console/ConsoleKt.class"
    "Loopback" -> "loopback/LoopbackKt.class"
    "Objects" -> "objects/ObjectsKt.class"
    "Values" -> "values/ValuesKt.class"
    "Web" -> "web/WebKt.class"
    "Wifi" -> "wifi/WifiDemoKt.class"
    "Scan" -> "scan/ScanKt.class"
    "Lcd" -> "lcd/LcdKt.class"
    "LcdControls" -> "controls/LcdControlsKt.class"
    "Backlight" -> "backlight/BacklightKt.class"
    else -> throw GradleException("Unknown -Papp=$selectedApp. Choose MyBlink, Calls, Values, Objects, Hardware, Store, Buses, Console, Loopback, Web, Wifi, Fade, Scan, Lcd, LcdControls or Backlight.")
}
val lcdTools = sourceSets.create("lcdTools") {
    java.srcDir("../../sdk/hardware-api/src/lcdTools/java")
}
tasks.named<JavaCompile>(lcdTools.compileJavaTaskName) { options.release.set(21) }
dependencies {
    add(lcdTools.implementationConfigurationName, "org.ow2.asm:asm-tree:9.6")
}
val linkedClass = layout.buildDirectory.file("linked/$selectedApp.class")
val prepareGuest = tasks.register<JavaExec>("prepareGuest") {
    dependsOn("classes", lcdTools.classesTaskName)
    classpath = lcdTools.runtimeClasspath
    mainClass.set("LcdLinker")
    val classes = layout.buildDirectory.dir("classes/kotlin/main").get().asFile
    args(entryClass.removeSuffix(".class"), classes.resolve("dev/birchvm/hardware/Lcd.class"),
        linkedClass.get().asFile, classes)
}

val myImage = layout.buildDirectory.file("$selectedApp.bvm")
val myPack = tasks.register<Exec>("myPack") {
    dependsOn(prepareGuest)
    workingDir = rootDir
    commandLine("cargo", "run", "--quiet", "--locked", "--", "build",
        linkedClass.get().asFile,
        "--method", "main", "--output", myImage.get().asFile)
}

tasks.register<Exec>("preview") {
    dependsOn(myPack)
    workingDir = rootDir
    commandLine("cargo", "run", "--quiet", "--locked", "--", "simulate", myImage.get().asFile)
}

tasks.register<Exec>("ota") {
    dependsOn(myPack)
    workingDir = rootDir
    val localPython = rootProject.file("build/esp-env/Scripts/python.exe")
    val python = providers.gradleProperty("python").getOrElse(
        if (localPython.exists()) localPython.absolutePath else "python")
    commandLine(python, "platforms/esp8266/ota.py", myImage.get().asFile)
    providers.gradleProperty("host").orNull?.let { args("--host", it) }
}

for (task in listOf("firmware", "flash")) {
    tasks.register<Exec>(task) {
        dependsOn(myPack)
        workingDir = rootDir
        val localPython = rootProject.file("build/esp-env/Scripts/python.exe")
        val python = providers.gradleProperty("python").getOrElse(
            if (localPython.exists()) localPython.absolutePath else "python")
        commandLine(python, "platforms/esp8266/firmware.py", myImage.get().asFile)
        providers.gradleProperty("wifi").orNull?.let { args("--wifi", it) }
        if (task == "flash") {
            val port = providers.gradleProperty("port").orNull
            if (!port.isNullOrBlank()) args("--port", port)
            doFirst { require(!port.isNullOrBlank()) { "Specify -Pport=COM3 for Flash upload" } }
        }
    }
}
