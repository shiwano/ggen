plugins {
    `java-library`
    id("com.diffplug.spotless") version "8.12.0"
    id("com.vanniktech.maven.publish") version "0.37.0"
}

group = "io.github.shiwano"

version =
    Regex("""String VERSION = "([^"]+)";""")
        .find(file("src/main/java/io/github/shiwano/ggen/GGenVersion.java").readText())!!
        .groupValues[1]

val jackson = "2.23.0"

repositories { mavenCentral() }

sourceSets {
    main { java.srcDir("src/generated/java") }
    create("generator")
}

dependencies {
    api("com.fasterxml.jackson.core:jackson-databind:$jackson")
    "generatorImplementation"("com.fasterxml.jackson.core:jackson-databind:$jackson")
    testImplementation(platform("org.junit:junit-bom:6.1.3"))
    testImplementation("org.junit.jupiter:junit-jupiter")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

dependencyLocking { lockAllConfigurations() }

tasks.withType<JavaCompile>().configureEach {
    options.release = 21
    options.encoding = "UTF-8"
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Werror"))
}

tasks.javadoc {
    (options as StandardJavadocDocletOptions).apply {
        addStringOption("Xdoclint:all,-missing", "-quiet")
        addBooleanOption("Werror", true)
    }
}

tasks.jar { manifest { attributes("Automatic-Module-Name" to "io.github.shiwano.ggen") } }

tasks.test {
    useJUnitPlatform()
    maxHeapSize = "1g"
    environment("GGEN_TEST_CLASSPATH", sourceSets.main.get().runtimeClasspath.asPath)
    environment("GGEN_API_KEY", "secret")
    testLogging { exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
}

tasks.register<JavaExec>("generate") {
    description = "Writes src/generated from openapi.json."
    classpath = sourceSets["generator"].runtimeClasspath
    mainClass = "Generate"
    args(rootDir.resolve("../../openapi.json"), rootDir.resolve("src/generated/java"))
    finalizedBy("spotlessJavaApply")
}

tasks.register("lint") {
    description = "Compiles with every warning an error, checks the format and the Javadoc."
    dependsOn("compileJava", "compileTestJava", "compileGeneratorJava", "spotlessCheck", "javadoc")
}

spotless {
    java {
        target("src/**/*.java")
        googleJavaFormat("2.0.0")
    }
    kotlinGradle { ktfmt("0.62").kotlinlangStyle() }
}

mavenPublishing {
    publishToMavenCentral(automaticRelease = true)
    signAllPublications()
    coordinates("io.github.shiwano", "ggen", version.toString())
    pom {
        name = "ggen"
        description =
            "Image, video, and audio generation on the local GPU with a ggen child process"
        url = "https://github.com/shiwano/ggen/tree/main/clients/java"
        licenses {
            license {
                name = "MIT"
                url = "https://github.com/shiwano/ggen/blob/main/LICENSE"
            }
        }
        developers {
            developer {
                id = "shiwano"
                name = "Shogo Iwano"
                url = "https://github.com/shiwano"
            }
        }
        scm {
            url = "https://github.com/shiwano/ggen"
            connection = "scm:git:https://github.com/shiwano/ggen.git"
            developerConnection = "scm:git:ssh://git@github.com/shiwano/ggen.git"
        }
    }
}
