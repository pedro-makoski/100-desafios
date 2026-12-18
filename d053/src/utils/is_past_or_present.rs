use chrono::{NaiveDate, Utc};
use validator::ValidationError;

pub fn is_past_or_present(data: &NaiveDate) -> Result<(), ValidationError> {
    let hoje = Utc::now().date_naive();

    if *data > hoje {
        let mut error = ValidationError::new("data_past_or_present");
        error.message = Some("A data deve ser hoje ou no passado".into());

        return Err(error);
    }

    Ok(())
}
