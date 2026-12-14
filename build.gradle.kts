plugins {
    application
    kotlin("jvm") version "2.4.21"
}

application { mainClass.set("ru.securitytrip.MainKt") }

group = "ru.securitytrip"
version = "0.0.8-dev.1"

repositories {
    mavenCentral()
}

dependencies {
    testImplementation(kotlin("test"))
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

kotlin {
    jvmToolchain(21)
}

// Force javac to emit both wide pool indices and jumps beyond signed short range.
val wideSource = layout.buildDirectory.file("generated/fixtures/Wide.java")
val generateWide = tasks.register("generateWide") {
    outputs.file(wideSource)
    doLast {
        wideSource.get().asFile.writeText(buildString {
            appendLine("public class Wide { public static int calculate(int n) { int x = 0;")
            repeat(300) { appendLine("x += ${100000 + it};") }
            appendLine("while (n-- > 0) {")
            repeat(11000) { appendLine("x++;") }
            appendLine("} return x; } }")
        })
    }
}

// Keep native stubs outside the bounded guest class directory.
val compileHardwareApi = tasks.register<JavaCompile>("compileHardwareApi") {
    source("sdk/hardware-api/src/main/java")
    classpath = files()
    options.release.set(8)
    destinationDirectory.set(layout.buildDirectory.dir("hardware-api"))
}

val compileFixtures = tasks.register<JavaCompile>("compileFixtures") {
    source("tests/fixtures", "examples/blink/src/main/java", generateWide)
    classpath = files(compileHardwareApi)
    options.release.set(8)
    destinationDirectory.set(layout.buildDirectory.dir("fixtures"))
}

val vectors = layout.buildDirectory.file("oracle.txt")
val oracle = tasks.register<JavaExec>("oracle") {
    classpath = files(compileFixtures)
    mainClass.set("Oracle")
    outputs.file(vectors)
    args(vectors.get().asFile)
}

tasks.named("run") { dependsOn(compileFixtures) }

tasks.test {
    dependsOn(oracle)
    inputs.files(compileFixtures, vectors)
    systemProperty("oracle", vectors.get().asFile)
    useJUnitPlatform()
    dependsOn(compileFixtures)
    systemProperty("fixtures", compileFixtures.get().destinationDirectory.get().asFile)
}