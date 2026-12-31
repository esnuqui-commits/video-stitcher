//! Spanish wording for messages produced by the engine crates, which only speak English.

/// `(English fragment, Spanish fragment)`, applied in order; longer sentences come first.
const PHRASES: &[(&str, &str)] = &[
    (
        "Coverage is unavailable for the current calibration; fix geometry or disable constrained look before recording.",
        "Esta calibración no permite limitar la vista. Desactiva «No salirse de la imagen» antes de grabar.",
    ),
    (
        "Coverage unavailable: background worker crashed; edit geometry or toggle Constrained Look to retry.",
        "No se pudieron calcular los límites de la imagen. Desactiva y activa «No salirse de la imagen» para reintentarlo.",
    ),
    (
        "Background coverage worker crashed repeatedly; constrained look is unavailable until geometry or viewport changes.",
        "No se pudieron calcular los límites de la imagen. Vuelve a cargar tu cámara para reintentarlo.",
    ),
    (
        "Timing needs a check. Match an event in both cameras, then continue.",
        "Hay que revisar la sincronización. Busca un mismo instante en las dos cámaras y sigue.",
    ),
    (
        "no overlapping calibration frames could be selected from the videos",
        "los vídeos no tienen imágenes en común para calibrar",
    ),
    (
        "the encoder or driver produced incompatible dimensions",
        "el codificador ha dado un tamaño que no corresponde",
    ),
    ("encoded picture is", "la imagen creada es"),
    (
        "not enough unified memory for",
        "no hay memoria suficiente para",
    ),
    (
        "not enough GPU memory for",
        "no hay memoria de vídeo suficiente para",
    ),
    (
        "not enough VRAM for",
        "no hay memoria de vídeo suficiente para",
    ),
    (
        "no lookahead unified memory allowance is available",
        "no queda memoria para la anticipación",
    ),
    (
        "no lookahead VRAM allowance is available",
        "no queda memoria de vídeo para la anticipación",
    ),
    (
        "disable lookahead or use packet-ring/two-pass mode",
        "pon la Anticipación a 0 o cierra otros programas",
    ),
    ("decoder reserve", "reservados para leer el vídeo"),
    ("s lookahead (", " s de anticipación ("),
    (" frames; max <= ", " fotogramas; máximo "),
    (" frames; needs ", " fotogramas; necesita "),
    ("; needs ", "; necesita "),
    (", usable ", ", disponibles "),
    ("GB free", "GB libres"),
    (
        "no encoder found for codec",
        "no hay codificador para el códec",
    ),
    (" — is FFmpeg built with the right encoder?", ""),
    ("output dimensions", "el tamaño de salida"),
    ("exceed the maximum", "supera el máximo"),
    ("supported by", "que admite"),
    (" encoder '", " con el codificador '"),
    (
        "invalid encoder configuration",
        "configuración del códec no válida",
    ),
    (
        "exceeded the reuse age limit",
        "ha llegado con demasiado retraso",
    ),
    ("image has not arrived", "todavía no ha llegado"),
    ("source init (", "al abrir el vídeo ("),
    ("frame read:", "al leer el vídeo:"),
    ("invalid input path (", "ruta no válida ("),
    ("file not found", "no se encuentra el archivo"),
    ("not a regular file", "no es un archivo normal"),
    ("file is empty", "el archivo está vacío"),
    ("permission denied", "sin permiso para abrirlo"),
    ("Permission denied", "Permiso denegado"),
    (
        "No such file or directory",
        "No existe el archivo o la carpeta",
    ),
    ("No space left on device", "No queda espacio en el disco"),
    (
        "Invalid data found when processing input",
        "el archivo está dañado o no es un vídeo",
    ),
    ("No route to host", "no se encuentra la cámara en la red"),
    ("Connection refused", "la cámara rechaza la conexión"),
    ("Connection timed out", "la cámara no responde"),
    ("Operation timed out", "la cámara no responde"),
    ("Network is unreachable", "no hay conexión de red"),
    (
        "Server returned 401 Unauthorized (authorization failed)",
        "usuario o contraseña incorrectos",
    ),
    (
        "Server returned 404 Not Found",
        "la dirección de la cámara no existe",
    ),
    ("401 Unauthorized", "usuario o contraseña incorrectos"),
    ("Input/output error", "error al leer o escribir"),
    ("output cancelled", "exportación cancelada"),
    ("egress cancelled", "emisión cancelada"),
    ("calibration cancelled", "calibración cancelada"),
    ("project execution cancelled", "proceso cancelado"),
    (
        "sink initialization failed",
        "no se pudo crear el archivo de salida",
    ),
    (
        "sink finalization failed",
        "no se pudo terminar el archivo de salida",
    ),
    ("sink rejected frame", "no se pudo guardar el fotograma"),
    ("invalid field region", "zona de la pista no válida"),
    (
        "calibration must have at least one lens",
        "la calibración debe tener al menos una lente",
    ),
    (
        " calibration needs exactly ",
        ": la calibración necesita exactamente ",
    ),
    (
        "cannot read calibration file",
        "no se puede leer la calibración",
    ),
    (
        "cannot save calibration file",
        "no se puede guardar la calibración",
    ),
    (
        "calibration file too large",
        "el archivo de calibración es demasiado grande",
    ),
    (
        "invalid calibration JSON",
        "el archivo de calibración no es válido",
    ),
    ("invalid calibration", "calibración no válida"),
    (
        "calibration change requires rebuilding the session",
        "hay que volver a abrir los vídeos con la nueva calibración",
    ),
    (
        "camera index is outside the calibration",
        "esa cámara no está en la calibración",
    ),
    (
        "source point must be finite and within [0, 1]",
        "el punto está fuera de la imagen",
    ),
    (
        "source point has no finite mapped direction",
        "ese punto no es válido",
    ),
    (
        "calibration does not produce a valid covered native panorama",
        "esta calibración no permite la panorámica completa",
    ),
    ("invalid sync offset", "desfase no válido"),
    (
        "expected a finite decimal number in milliseconds",
        "escribe un número en milisegundos",
    ),
    ("must be finite and >= 0", "debe ser 0 o más"),
    ("must be finite", "debe ser un número"),
    ("must be > 0", "debe ser mayor que 0"),
    ("must be positive", "debe ser mayor que 0"),
    ("must be in [", "debe estar entre ["),
    (
        "frame data size mismatch",
        "el tamaño de la imagen no coincide",
    ),
    ("frame size mismatch", "el tamaño de la imagen no coincide"),
    ("unsupported frame variant", "tipo de imagen no admitido"),
    ("invalid config", "configuración no válida"),
    (
        "operation requires the GPU executor",
        "esta opción necesita la gráfica",
    ),
    (
        "video frame rate is unknown; timed playback is unavailable",
        "no se sabe la velocidad del vídeo y no se puede reproducir",
    ),
    (
        "video frame rate is unknown; cannot select calibration frames by time",
        "no se sabe la velocidad del vídeo y no se puede calibrar",
    ),
    (
        "no frames available at the requested sync offset",
        "no hay imagen con ese desfase",
    ),
    (
        "no frame available at the requested position",
        "no hay imagen en ese punto",
    ),
    (
        "is unavailable at its expected time",
        "no está donde debería",
    ),
    (
        "incompatible segment",
        "esta parte no encaja con las demás:",
    ),
    ("audio extraction failed", "no se pudo leer el audio"),
    ("no audio in", "no hay audio en"),
    ("empty audio signal", "el audio está vacío"),
    (
        "audio has no varying signal for synchronization",
        "el audio no sirve para sincronizar",
    ),
    (
        "audio correlation has no distinct matching offset",
        "no se ha encontrado el desfase con el audio",
    ),
    (
        "later audio probes conflict with the initial offset",
        "el audio da desfases distintos",
    ),
    (
        "invalid processing window start time",
        "inicio del tramo no válido",
    ),
    (
        "invalid processing window end time",
        "final del tramo no válido",
    ),
    ("invalid frame rate", "fotogramas por segundo no válidos"),
    ("resolves to zero frames", "no contiene ningún fotograma"),
    ("processing window", "el tramo"),
    (
        "at least one media input is required",
        "falta elegir un vídeo",
    ),
    (
        "cannot mix local files and network streams in one source",
        "no se pueden mezclar archivos y cámaras en directo",
    ),
    (
        "; only local files and `rtsp://` are supported",
        "; solo se admiten archivos y direcciones rtsp://",
    ),
    ("unsupported URI scheme", "tipo de dirección no admitido"),
    (
        "invalid local file:// URL",
        "dirección de archivo no válida",
    ),
    (
        "file path contains invalid control characters",
        "la ruta contiene caracteres no válidos",
    ),
    (
        "expected a nonempty rtsp:// URL without whitespace or control characters",
        "escribe una dirección rtsp:// sin espacios",
    ),
    (
        "expected a positive FPS cadence or numerator/denominator (e.g. 30 or 30000/1001)",
        "escribe los fotogramas por segundo, por ejemplo 20 o 30000/1001",
    ),
    (
        "stream is not seekable",
        "no se puede saltar dentro del vídeo",
    ),
    ("no video stream found", "el archivo no contiene vídeo"),
    (
        "live input frame has no presentation timestamp",
        "la cámara no envía la hora de cada imagen",
    ),
    (
        "requires even width and height",
        "necesita ancho y alto pares",
    ),
    ("odd dimensions", "tamaño impar"),
    ("format conversion", "conversión de formato"),
    (
        "cannot read lens profile",
        "no se puede leer el perfil de lente",
    ),
    (
        "cannot parse lens profile",
        "el perfil de lente no es válido",
    ),
    ("Cannot read model", "No se puede leer el modelo"),
    ("lookahead must be zero", "la anticipación debe ser 0"),
    ("output path", "la ruta de salida"),
    ("collides with", "coincide con"),
    ("fatal egress failure", "fallo de la emisión"),
    ("egress transport failed", "se ha cortado la emisión"),
    (
        "invalid egress configuration",
        "configuración de emisión no válida",
    ),
    ("invalid stitch config", "configuración de imagen no válida"),
    (
        "YUV buffer mapping failed",
        "la gráfica no ha devuelto la imagen",
    ),
    (
        "no inference backends compiled or loaded",
        "no se ha podido cargar el motor de IA",
    ),
    ("No pipeline", "No hay ningún vídeo abierto"),
    ("No input dimensions", "No se sabe el tamaño del vídeo"),
    ("no GPU context", "sin gráfica"),
    ("camera ", "cámara "),
    ("audio: ", "audio: "),
    ("source: ", "vídeo: "),
    ("session: ", "proceso: "),
    ("encoder: ", "códec: "),
    ("calibration: ", "calibración: "),
    ("sink: ", "salida: "),
    ("render error: ", "error de imagen: "),
    ("GPU error: ", "error de la gráfica: "),
    ("I/O error: ", "error de archivo: "),
    (" frame ", " fotograma "),
    (" bytes, need at least ", " bytes, hacen falta al menos "),
    ("expected ", "se esperaba "),
    (" dropped", " perdidos"),
    (", got ", ", y es "),
];

/// Translate the known parts of an engine message; unknown technical detail is kept as is.
pub(crate) fn text(message: &str) -> String {
    let mut message = message.to_string();
    for (english, spanish) in PHRASES {
        if message.contains(english) {
            message = message.replace(english, spanish);
        }
    }
    message
}

/// Calibration stage names shown under the button.
pub(crate) fn step(name: &str) -> String {
    match name {
        "Probing" => "Leyendo los vídeos…",
        "AudioSync" => "Sincronizando el audio…",
        "ExtractingFrames" => "Sacando fotogramas…",
        "Optimizing" => "Calculando…",
        other => other,
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn engine_messages_read_in_spanish() {
        assert_eq!(
            super::text(
                "not enough unified memory for 3.0s lookahead (90 frames; max <= 1.2s / 36 frames; needs 1.20 GB, usable 0.50 GB)"
            ),
            "no hay memoria suficiente para 3.0 s de anticipación (90 fotogramas; máximo 1.2s / 36 fotogramas; necesita 1.20 GB, disponibles 0.50 GB)"
        );
        assert_eq!(super::text("Ya está en español"), "Ya está en español");
    }
}
