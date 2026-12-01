use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct CreateItemInput {
    #[validate(length(
        min = 3,
        max = 80,
        message = "Tiêu đề công việc phải có từ 3 đến 80 ký tự."
    ))]
    pub title: String,

    #[validate(length(max = 200, message = "Ghi chú không được vượt quá 200 ký tự."))]
    pub note: String,
}

pub fn validate_create_item(input: &CreateItemInput) -> Result<(), Vec<String>> {
    match input.validate() {
        Ok(()) => Ok(()),
        Err(errors) => {
            let messages = errors
                .field_errors()
                .values()
                .flat_map(|field_errs| field_errs.iter())
                .map(|err| {
                    err.message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("Dữ liệu không hợp lệ ({})", err.code))
                })
                .collect::<Vec<_>>();
            Err(messages)
        }
    }
}
