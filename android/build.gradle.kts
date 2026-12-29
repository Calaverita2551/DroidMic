plugins {
    id("com.android.application") version "9.5.3" apply false
    // Kotlin va integrado en el plugin de Android 9; esta línea fija su versión.
    id("org.jetbrains.kotlin.android") version "2.4.21" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21" apply false
}
