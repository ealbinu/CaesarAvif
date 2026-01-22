use image::ImageReader;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path};
use tauri::Emitter;
use walkdir::WalkDir;

use base64::{engine::general_purpose, Engine as _};
use serde_json::json;
use regex::Regex;

#[derive(Debug, Deserialize, Serialize, Clone)]
struct ResizeConfig {
    enabled: bool,
    width: Option<u32>,
    height: Option<u32>,
    fit: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[allow(non_snake_case)]
struct Config {
    deleteOriginals: bool,
    outputFormats: Vec<String>,
    quality: u8,
    resize: ResizeConfig,
    seoEnabled: bool,
    openaiApiKey: String,
    updateReferences: bool,
    seoTagsEnabled: bool,
}

#[derive(Debug, Deserialize)]
struct AiSeoResponse {
    filename: String,
    alt: String,
    title: String,
}

async fn get_ai_seo_data(api_key: &str, image_path: &Path) -> Result<AiSeoResponse, String> {
    let img = image::open(image_path).map_err(|e| e.to_string())?;
    // Resize for AI analysis to save bandwidth and speed up
    let resized = img.resize(512, 512, image::imageops::FilterType::Triangle);
    let mut buffer = std::io::Cursor::new(Vec::new());
    resized.write_to(&mut buffer, image::ImageFormat::Jpeg).map_err(|e| e.to_string())?;
    let base64_image = general_purpose::STANDARD.encode(buffer.into_inner());

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .json(&json!({
            "model": "gpt-4o-mini",
            "messages": [
                {
                    "role": "system",
                    "content": "You are an SEO expert. Analyze the image and provide: 1) A concise filename (no extension, lowercase, hyphens), 2) A descriptive ALT text (max 125 chars), 3) A catchy TITLE (max 60 chars). Your response MUST be a JSON object with keys: 'filename', 'alt', 'title'."
                },
                {
                    "role": "user",
                    "content": [
                        {
                            "type": "text",
                            "text": "Analyze this image for SEO."
                        },
                        {
                            "type": "image_url",
                            "image_url": {
                                "url": format!("data:image/jpeg;base64,{}", base64_image)
                            }
                        }
                    ]
                }
            ],
            "response_format": { "type": "json_object" },
            "max_tokens": 150
        }))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let json: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
    let content = json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("Failed to get response from OpenAI")?;
    
    let seo_data: AiSeoResponse = serde_json::from_str(content).map_err(|e| e.to_string())?;

    // Sanitize filename
    let sanitized_filename: String = seo_data.filename
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect::<String>()
        .to_lowercase();

    Ok(AiSeoResponse {
        filename: sanitized_filename,
        alt: seo_data.alt,
        title: seo_data.title,
    })
}

fn update_file_references_advanced(
    dir: &Path,
    old_filename: &str,
    new_filename: &str,
    seo_data: Option<&AiSeoResponse>,
    dimensions: Option<(u32, u32)>,
) -> Result<(), String> {
    let text_exts = ["html", "css", "js", "ts", "vue", "jsx", "tsx", "json", "md", "txt"];
    let (width, height) = dimensions.unwrap_or((0, 0));

    for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            let path = entry.path();
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                if text_exts.contains(&ext_str.as_str()) {
                    if let Ok(content) = fs::read_to_string(path) {
                        if !content.contains(old_filename) {
                            continue;
                        }

                        let mut new_content = content.clone();

                        if ext_str == "html" || ext_str == "vue" {
                            // Find img tags that contain the old filename in src
                            let pattern = format!(r#"(<img[^>]*src=["'])([^"']*?{})(["'][^>]*>)"#, regex::escape(old_filename));
                            let re = Regex::new(&pattern).map_err(|e| e.to_string())?;
                            
                            new_content = re.replace_all(&new_content, |caps: &regex::Captures| {
                                if let Some(seo) = seo_data {
                                    format!(
                                        r#"<picture>
  <source srcset="{}" type="image/avif">
  <img src="{}" alt="{}" title="{}" width="{}" height="{}" loading="lazy">
</picture>"#,
                                        new_filename, new_filename, seo.alt, seo.title, width, height
                                    )
                                } else {
                                    format!("{}{}{}", &caps[1], new_filename, &caps[3])
                                }
                            }).to_string();
                        } else {
                            new_content = new_content.replace(old_filename, new_filename);
                        }

                        if new_content != content {
                            if let Err(e) = fs::write(path, new_content) {
                                return Err(format!("Failed to write to {:?}: {}", path, e));
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[derive(Clone, Serialize)]
struct LogPayload {
    message: String,
    #[serde(rename = "type")]
    log_type: String,
}

impl LogPayload {
    fn new(msg: &str, t: &str) -> Self {
        Self {
            message: msg.to_string(),
            log_type: t.to_string(),
        }
    }
}

fn send_log<R: tauri::Runtime>(app: &tauri::AppHandle<R>, message: &str, log_type: &str) {
    let _ = app.emit("log-update", LogPayload::new(message, log_type));
}

fn convert_image<R: tauri::Runtime>(app: &tauri::AppHandle<R>, input: &Path, output: &Path, config: &Config) -> Result<(u32, u32), String> {
    let filename = input.file_name().unwrap_or_default().to_string_lossy();
    
    // Attempt to open and decode
    send_log(app, &format!("Decodificando {}...", filename), "processing");
    let img = ImageReader::open(input)
        .map_err(|e| format!("Failed to open: {}", e))?
        .decode()
        .map_err(|e| format!("Failed to decode: {}", e))?;
    
    let mut final_img = img;

    // Resize
    if config.resize.enabled {
        let width = config.resize.width.unwrap_or(final_img.width());
        let height = config.resize.height.unwrap_or(final_img.height());
        send_log(app, &format!("Redimensionando {}...", filename), "processing");
        final_img = final_img.resize(width, height, image::imageops::FilterType::Lanczos3);
    }

    let final_dimensions = (final_img.width(), final_img.height());

    // Save as AVIF
    send_log(app, &format!("Guardando AVIF (esto puede tardar)..."), "processing");
    final_img.save_with_format(output, image::ImageFormat::Avif)
        .map_err(|e| format!("Failed to save AVIF: {}", e))?;
    
    Ok(final_dimensions)
}

#[tauri::command]
async fn start_processing<R: tauri::Runtime>(
    app: tauri::AppHandle<R>,
    paths: Vec<String>,
    config: Config,
) {
    let app_handle = app.clone();

    // Offload to async runtime
    tauri::async_runtime::spawn(async move {
        process_images(app_handle, paths, config).await;
    });
}

async fn process_images<R: tauri::Runtime>(app: tauri::AppHandle<R>, paths: Vec<String>, config: Config) {
    send_log(&app, "Iniciando escaneo de archivos...", "processing");

    let mut files_to_process = Vec::new();
    let allowed_exts: Vec<String> = config
        .outputFormats
        .iter()
        .map(|f| format!(".{}", f.to_lowercase()))
        .collect();

    for path_str in paths {
        let path = Path::new(&path_str);
        if path.is_file() {
            if let Some(ext) = path.extension() {
                let ext_str = format!(".{}", ext.to_string_lossy().to_lowercase());
                if allowed_exts.contains(&ext_str) && ext_str != ".avif" {
                    files_to_process.push(path_str.clone());
                }
            }
        } else if path.is_dir() {
            for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() {
                    let p = entry.path();
                    if let Some(ext) = p.extension() {
                        let ext_str = format!(".{}", ext.to_string_lossy().to_lowercase());
                        if allowed_exts.contains(&ext_str) && ext_str != ".avif" {
                            files_to_process.push(p.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
    }

    if files_to_process.is_empty() {
        send_log(&app, "No se encontraron imágenes compatibles.", "error");
        let _ = app.emit("process-complete", ());
        return;
    }

    send_log(
        &app,
        &format!(
            "Se encontraron {} imágenes. Procesando...",
            files_to_process.len()
        ),
        "info",
    );

    let mut completed = 0;
    let mut errors = 0;

    for file_path_str in files_to_process {
        let path = Path::new(&file_path_str);
        let mut filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();

        send_log(&app, &format!("Procesando {}...", filename), "processing");

        let mut output_path = path.with_extension("avif");
        let mut seo_data: Option<AiSeoResponse> = None;

        if config.seoEnabled && !config.openaiApiKey.is_empty() {
            send_log(&app, &format!("Consultando IA para {}...", filename), "processing");
            match get_ai_seo_data(&config.openaiApiKey, path).await {
                Ok(data) => {
                    send_log(&app, &format!("IA sugirió: {}.avif", data.filename), "info");
                    output_path = path.parent().unwrap_or_else(|| Path::new(".")).join(format!("{}.avif", data.filename));
                    filename = format!("{} (IA)", filename);
                    seo_data = Some(data);
                }
                Err(e) => {
                    send_log(&app, &format!("Error de IA, usando nombre original: {}", e), "error");
                }
            }
        }


        match convert_image(&app, path, &output_path, &config) {
            Ok(final_dims) => {
                completed += 1;
                send_log(
                    &app,
                    &format!("Completado: {}.", filename),
                    "success",
                );

                if config.updateReferences {
                    let parent_dir = path.parent().unwrap_or_else(|| Path::new("."));
                    let old_filename = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let new_filename = output_path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    
                    send_log(&app, &format!("Actualizando referencias de {} en {}...", old_filename, parent_dir.display()), "processing");
                    
                    let seo_to_pass = if config.seoTagsEnabled { seo_data.as_ref() } else { None };
                    
                    if let Err(e) = update_file_references_advanced(parent_dir, &old_filename, &new_filename, seo_to_pass, Some(final_dims)) {
                        send_log(&app, &format!("Error actualizando referencias: {}", e), "error");
                    }
                }

                if config.deleteOriginals {
                    if let Err(e) = fs::remove_file(path) {
                        send_log(
                            &app,
                            &format!("Error eliminando original: {}", e),
                            "error",
                        );
                    }
                }
            }
            Err(e) => {
                errors += 1;
                send_log(
                    &app,
                    &format!("Error convirtiendo: {}", e),
                    "error",
                );
            }
        }
    }

    send_log(
        &app,
        &format!("Proceso finalizado. {} completados, {} errores.", completed, errors),
        "success",
    );
    let _ = app.emit("process-complete", ());
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![start_processing])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
