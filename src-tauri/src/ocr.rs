//! Reads text from a PNG with the OCR built into Windows. Offline, no network.

use claudia_core::ocr;

#[cfg(windows)]
fn recognize(png: Vec<u8>) -> Result<String, String> {
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

    let e = |err: windows::core::Error| err.message();
    let stream = InMemoryRandomAccessStream::new().map_err(e)?;
    let writer = DataWriter::CreateDataWriter(&stream).map_err(e)?;
    writer.WriteBytes(&png).map_err(e)?;
    writer.StoreAsync().map_err(e)?.get().map_err(e)?;
    writer.DetachStream().map_err(e)?;
    stream.Seek(0).map_err(e)?;
    let decoder = BitmapDecoder::CreateAsync(&stream).map_err(e)?.get().map_err(e)?;
    let bitmap = decoder.GetSoftwareBitmapAsync().map_err(e)?.get().map_err(e)?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().map_err(|_| {
        "Windows has no text reader for your language. Open Settings, Time and language, Language, and add a language with text recognition.".to_string()
    })?;
    let result = engine.RecognizeAsync(&bitmap).map_err(e)?.get().map_err(e)?;
    Ok(result.Text().map_err(e)?.to_string())
}

#[cfg(not(windows))]
fn recognize(_png: Vec<u8>) -> Result<String, String> {
    Err("Scanning text works on Windows only.".into())
}

/// Scans PNG bytes and returns the text. Shared by the widget and the phone page.
pub async fn scan_png(data: Vec<u8>) -> Result<String, String> {
    let (w, h) = ocr::png_size(&data).ok_or("That is not a PNG image.")?;
    ocr::check_size(w, h)?;
    let raw = tauri::async_runtime::spawn_blocking(move || recognize(data))
        .await
        .map_err(|e| e.to_string())??;
    ocr::finish(&raw)
}

/// Scans a PNG image and returns its text.
#[tauri::command]
pub async fn ocr_image(request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(data) = request.body() else {
        return Err("Expected image bytes.".into());
    };
    scan_png(data.clone()).await
}
