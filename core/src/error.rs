use thiserror::Error;

#[derive(Error, Debug)]
pub enum ToolError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Failed to parse private key")]
    ParseKeyError,

    #[error("Failed to get app directories")]
    AppDirError,

    // je conserve le type QUIC d'origine dans chaque variante : un message
    // aplati en String perd le code d'erreur et complique le diagnostic
    #[error("QUIC connection error: {0}")]
    ConnectionError(#[from] quinn::ConnectionError),

    #[error("QUIC write error: {0}")]
    WriteError(#[from] quinn::WriteError),

    #[error("QUIC read error: {0}")]
    ReadError(#[from] quinn::ReadError),

    #[error("QUIC read exact error: {0}")]
    ReadExactError(#[from] quinn::ReadExactError),

    #[error("Certificate error: {0}")]
    CertError(#[from] rcgen::Error),

    #[error("Transfert annulé par l'utilisateur")]
    Cancelled,

    #[error("Transfert annulé par le destinataire")]
    RemoteCancel,

    #[error("Transfert refusé par le destinataire")]
    Refused,

    #[error("Stream closed")]
    ClosedStream(#[from] quinn::ClosedStream),

    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("TLS error: {0}")]
    TlsError(#[from] rustls::Error),
}


