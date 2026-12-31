plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "io.github.mirza_n_islam.riwaq"
    compileSdk = 36
    defaultConfig {
        applicationId = "io.github.mirza_n_islam.riwaq"
        minSdk = 26
        targetSdk = 36
        versionCode = 120
        versionName = "1.2.0"
    }
    signingConfigs {
        // the release key comes from the environment and is never kept in the repository
        System.getenv("RIWAQ_KEYSTORE")?.let { path ->
            create("release") {
                storeFile = file(path)
                storePassword = System.getenv("RIWAQ_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("RIWAQ_KEY_ALIAS")
                keyPassword = System.getenv("RIWAQ_KEY_PASSWORD")
            }
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "rules.pro")
            signingConfig = signingConfigs.findByName("release")
        }
    }
    // pictures, fonts and texts are shared with the desktop app
    sourceSets["main"].assets.srcDir("../../content/phone")
    sourceSets["main"].assets.srcDir(layout.buildDirectory.dir("shared"))
    sourceSets["main"].resources.srcDir(layout.buildDirectory.dir("lists"))
    testOptions.unitTests.isIncludeAndroidResources = true
    androidResources.noCompress += listOf("jpg", "woff2")
    lint.abortOnError = true
}

kotlin { jvmToolchain(21) }

val shared by tasks.registering(Sync::class) {
    into(layout.buildDirectory.dir("shared"))
    from("../../crates/desktop/ui/runtime.js") { into("ui") }
    from("../../crates/desktop/ui/fonts") { into("ui/fonts") }
    from("../../content/fonts") { into("fonts"); include("*.ttf") }
}
val lists by tasks.registering(Sync::class) {
    into(layout.buildDirectory.dir("lists"))
    from("../../content/dhikr.json")
}
tasks.named("preBuild") { dependsOn(shared, lists) }

dependencies {
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.robolectric:robolectric:4.16")
}
