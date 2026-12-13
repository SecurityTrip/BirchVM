plugins {
    kotlin("jvm") version "2.4.21"
}

group = "ru.securitytrip"
version = "1.0-SNAPSHOT"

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

val compileFixtures = tasks.register<JavaCompile>("compileFixtures") {
    source("tests/fixtures")
    classpath = files()
    options.release.set(8)
    destinationDirectory.set(layout.buildDirectory.dir("fixtures"))
}

tasks.test {
    useJUnitPlatform()
    dependsOn(compileFixtures)
    systemProperty("fixtures", compileFixtures.get().destinationDirectory.get().asFile)
}