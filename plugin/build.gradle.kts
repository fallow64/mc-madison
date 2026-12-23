plugins { java }

repositories {
    mavenCentral()
    maven("https://repo.papermc.io/repository/maven-public/")
}

java { toolchain.languageVersion = JavaLanguageVersion.of(25) }

dependencies {
    val paper = "io.papermc.paper:paper-api:26.3.build.277-stable"
    compileOnly(paper)
    testImplementation(paper)
    compileOnly("com.google.code.gson:gson:2.13.2")
    testImplementation("com.google.code.gson:gson:2.13.2")
    testImplementation("org.junit.jupiter:junit-jupiter:5.13.3")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

tasks.test { useJUnitPlatform() }
