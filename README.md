# DroidMic

Usa tu teléfono Android como micrófono de tu PC con Windows, por Wi-Fi.
*Use your Android phone as a Windows microphone over Wi-Fi.*

This app was entirely made with AI.

- Se vinculan escaneando un código QR / Pairing by QR code
- Audio cifrado con AES-256-GCM / Encrypted audio
- Reducción de ruido y realce de voz / Noise reduction and voice boost
- Español e inglés, tema claro y oscuro / Spanish and English, light and dark themes

## Requisitos

- Android 8.0 o más nuevo
- Windows (64 bits)
- [VB-CABLE](https://vb-audio.com/Cable/) de VB-Audio (donationware, se instala aparte)
- El teléfono y la PC en la misma red Wi-Fi

## Uso

1. Instala VB-CABLE y DroidMic en la PC.
2. Instala la app en el teléfono.
3. Inicia el receptor en la PC y escanea el QR desde el teléfono.
4. En Discord, OBS o Zoom elige **CABLE Output** como micrófono.

## Compilar

**Android:** abre la carpeta `android` en Android Studio y presiona Run.

**Windows:** con [Rust](https://rustup.rs) instalado, dentro de `windows`:

```
cargo build --release
```

Para crear el instalador, ejecuta `licencias.bat` y compila `installer.iss` con [Inno Setup](https://jrsoftware.org/isinfo.php) 6.3 o más nuevo.

## Créditos

Los efectos de vidrio de Android usan [AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass) de Kyant (Apache 2.0). Más detalles en [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
