use crate::llm::client::LLMClient;
use crate::llm::model::Message;
use crate::llm::system_prompts::OCR_SYSTEM_PROMPT;
use crate::sql;
use crate::sql::model::WindowInfoData;
use tauri::AppHandle;

#[derive(Debug, serde::Serialize)]
pub struct OcrResult {
    pub lines: Vec<String>,
}

pub async fn perform_ocr(
    app_handle: &AppHandle,
    window_info: WindowInfoData,
) -> Result<OcrResult, String> {
    let global_config = sql::get_config()?;

    let mut user_message =
        "Please extract all visible text from this screenshot and return it in markdown format."
            .to_string();

    // Add context if description is provided
    if !window_info.llm_description.is_empty() {
        user_message.push_str(&format!(
            "\n\nContext ({}): {}",
            window_info.title, window_info.llm_description
        ));
    }

    // Add category context if provided
    if !window_info.llm_category.is_empty() {
        user_message.push_str(&format!(
            "\n\nThis is from a {} application.",
            window_info.llm_category
        ));
    }

    user_message.push_str(
        "\n\nPlease answer with the text in markdown format only, no additional information.",
    );

    let messages = vec![
        Message::system(OCR_SYSTEM_PROMPT),
        Message::user(user_message, Some(window_info.screenshot_url)),
    ];

    let llm_client = LLMClient::from_config(global_config, false, None, 0.3, true);

    let (llm_response, _) = llm_client.complete_and_handle(app_handle, messages).await?;

    Ok(OcrResult {
        lines: llm_response
            .trim()
            .split('\n')
            .map(|line| line.to_string())
            .collect(),
    })
}

#[tauri::command]
pub async fn extract_text_from_screenshot(app_handle: AppHandle) -> Result<OcrResult, String> {
    // First take a screenshot using the existing functionality
    let window_info = crate::llm::image_analysis::take_screenshot(
        app_handle.clone(),
        "window".to_string(),
        true, // from_test = true to avoid saving to DB
    )
    .await?;

    // Then perform OCR on the screenshot
    perform_ocr(&app_handle, window_info).await
}
