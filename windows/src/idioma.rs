//! El texto en español es la clave; aquí está su versión en inglés.

pub fn t(english: bool, es: &'static str) -> &'static str {
    if !english {
        return es;
    }
    match es {
        "DroidMic para Windows" => "DroidMic for Windows",
        "Tu teléfono como micrófono de Windows" => "Your phone as a Windows microphone",
        "ESTADO DE CONEXIÓN" => "CONNECTION STATUS",
        "Receptor detenido" => "Receiver stopped",
        "Esperando audio del teléfono" => "Waiting for audio from the phone",
        "Recibiendo audio del teléfono" => "Receiving audio from the phone",
        "Audio por Wi-Fi · UDP 50005" => "Audio over Wi-Fi · UDP 50005",
        "TU TELÉFONO" => "YOUR PHONE",
        "Escanéalo desde DroidMic en tu teléfono" => "Scan it from DroidMic on your phone",
        "La PC y el teléfono deben estar en el mismo Wi-Fi." => {
            "PC and phone must be on the same Wi-Fi."
        }
        "Desvincular y crear otro QR" => "Unpair and create a new QR",
        "Para cambiarlo, detén el receptor." => "To change it, stop the receiver.",
        "Sin conexión de red" => "No network connection",
        "Conecta la PC al Wi-Fi para ver el QR." => "Connect the PC to Wi-Fi to see the QR.",
        "NIVEL DE AUDIO" => "AUDIO LEVEL",
        "ESCUCHARTE EN LA PC" => "HEAR YOURSELF ON THE PC",
        "Actívalo desde el teléfono para oír tu voz en estos audífonos." => {
            "Turn it on from your phone to hear your voice on these headphones."
        }
        "DISPOSITIVO DE AUDIO" => "AUDIO DEVICE",
        "Recomendado: CABLE Input. En Discord/OBS selecciona CABLE Output como micrófono." => {
            "Recommended: CABLE Input. In Discord/OBS choose CABLE Output as the microphone."
        }
        "Iniciar receptor" => "Start receiver",
        "Detener receptor" => "Stop receiver",
        "Llega audio que no puedo abrir: vuelve a escanear el QR desde el teléfono." => {
            "Audio is arriving that I can't open: scan the QR again from your phone."
        }
        "Asegúrate de que el teléfono y la PC estén en la misma red Wi-Fi." => {
            "Make sure the phone and the PC are on the same Wi-Fi network."
        }
        "Salida de audio" => "Audio output",
        "Escucharte en la PC" => "Hear yourself on the PC",
        "Se activa desde el teléfono." => "Turn it on from your phone.",
        "Configuración" => "Settings",
        "Idioma" => "Language",
        "Apariencia" => "Appearance",
        "Sistema" => "System",
        "Oscuro" => "Dark",
        "Claro" => "Light",
        "Sonidos al iniciar y detener" => "Start and stop sounds",
        "Iniciar el receptor al abrir" => "Start the receiver on launch",
        "Salida de Windows" => "Windows output",
        "La salida cambia la próxima vez que inicies el receptor." => {
            "The output changes the next time you start the receiver."
        }
        "Acerca de" => "About",
        "El audio va cifrado de tu teléfono a tu PC por tu red Wi-Fi." => {
            "Audio travels encrypted from your phone to your PC over your Wi-Fi."
        }
        "Hecho en Rust con egui y otras librerías libres." => {
            "Built in Rust with egui and other open source libraries."
        }
        "Usa VB-CABLE de VB-Audio (donationware): www.vb-cable.com" => {
            "Uses VB-CABLE by VB-Audio (donationware): www.vb-cable.com"
        }
        "Ver créditos" => "View credits",
        "Ver licencias" => "View licenses",
        "Cancelar" => "Cancel",
        "Guardar" => "Save",
        "¿Qué quieres hacer?" => "What do you want to do?",
        "Seguir en segundo plano" => "Keep running in background",
        "Minimizar" => "Minimize",
        "Salir y detener" => "Quit and stop",
        "Abrir DroidMic" => "Open DroidMic",
        "Salir" => "Quit",
        _ => es,
    }
}

/// Mensajes que arma el receptor (llevan nombres o detalles al final).
pub fn message(english: bool, text: &str) -> String {
    if !english {
        return text.to_string();
    }
    const PARTS: [(&str, &str); 8] = [
        ("Escuchándote por: ", "Playing your voice on: "),
        ("No puedo reproducir tu voz: ", "Can't play your voice: "),
        (
            "Pon tus audífonos como salida predeterminada de Windows",
            "Set your headphones as the default Windows output",
        ),
        (
            "Windows no tiene una salida predeterminada",
            "Windows has no default output",
        ),
        (
            "No se pudo abrir el puerto UDP 50005. ¿Ya hay otro DroidMic abierto?",
            "Could not open UDP port 50005. Is another DroidMic already open?",
        ),
        (
            "No se encontró un dispositivo de salida",
            "No output device found",
        ),
        (
            "No se pudo consultar la configuración de audio",
            "Could not read the audio configuration",
        ),
        (
            "No se pudo iniciar la salida de audio",
            "Could not start the audio output",
        ),
    ];
    PARTS
        .iter()
        .fold(text.to_string(), |out, (es, en)| out.replace(es, en))
}
