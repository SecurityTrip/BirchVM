import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm")
}

repositories { mavenCentral() }

kotlin {
    jvmToolchain(21)
    compilerOptions.jvmTarget.set(JvmTarget.JVM_1_8)
}
java {
    sourceCompatibility = JavaVersion.VERSION_1_8
    targetCompatibility = JavaVersion.VERSION_1_8
}
sourceSets.main { java.srcDir("../../sdk/hardware-api/src/main/java") }
tasks.compileJava { options.release.set(8) }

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
