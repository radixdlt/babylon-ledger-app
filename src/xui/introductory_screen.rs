use crate::app_error::AppError;
use crate::sign::sign_mode::ReviewType;

/// Con NBGL cada revisión tiene su propia portada (NbglReview / NbglStreamingReview):
/// aquí no se pinta nada. Se mantiene la firma de develop (ReviewType).
pub fn display(_review_type: ReviewType) -> Result<(), AppError> {
    Ok(())
}
