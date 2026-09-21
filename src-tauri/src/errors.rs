use serde::Serialize;

#[allow(dead_code)]
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    SetupAlreadyComplete,
    AuthenticationFailed,
    Unauthenticated,
    ValidationFailed,
    ActiveSessionExists,
    UsernameTaken,
    CurrentPasswordInvalid,
    PasswordReuse,
    DatabaseError,
    InitializationError,
    MediaNotFound,
    MediaUnsupported,
    DisplayUnavailable,
    CandidateWindowClosed,
    SessionInterrupted,
    AssessmentNotFound,
    AssessmentInUse,
    AssessmentDeleteFailed,
    AssessmentArchiveFailed,
    StageTitleRequired,
    StageTypeInvalid,
    StageTextInvalid,
    StageDurationInvalid,
    StageMediaInvalid,
    StageCueInvalid,
    StageReminderInvalid,
    StageNotReady,
    SessionNotFound,
    SessionDeleteFailed,
    ActiveSessionDeleteRequiresConfirmation,
    CueAudioUnavailable,
    CueAudioNotFound,
    CueAudioDecodeFailed,
    CandidateDisplayNotReady,
    ApplicationClosing,
}

#[derive(Debug, Serialize, Clone)]
pub struct AppError {
    pub code: ErrorCode,
    pub message: String,
}

impl std::fmt::Display for AppError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}

impl AppError {
    pub fn new(code: ErrorCode) -> Self {
        let message = match code {
            ErrorCode::AuthenticationFailed => "Unable to complete sign in.".into(),
            ErrorCode::CurrentPasswordInvalid => "Your current password is incorrect.".into(),
            ErrorCode::UsernameTaken => "This username may already be in use.".into(),
            ErrorCode::Unauthenticated => "Authentication is required.".into(),
            ErrorCode::SetupAlreadyComplete => "Initial account setup is already complete.".into(),
            ErrorCode::PasswordReuse => "Choose a password different from your current password.".into(),
            ErrorCode::ValidationFailed => "Please review the entered information.".into(),
            ErrorCode::ActiveSessionExists => "Another session is still active. End or discard it before starting a new session.".into(),
            ErrorCode::DatabaseError | ErrorCode::InitializationError => "Unable to initialize local application data.".into(),
            ErrorCode::MediaNotFound => "The selected media is no longer available.".into(),
            ErrorCode::MediaUnsupported => "This media format is not supported.".into(),
            ErrorCode::DisplayUnavailable => "The selected display is unavailable.".into(),
            ErrorCode::CandidateWindowClosed => "The candidate display window was closed.".into(),
            ErrorCode::SessionInterrupted => "This session was interrupted and must be restarted.".into(),
            ErrorCode::AssessmentNotFound => "Assessment was not found.".into(),
            ErrorCode::AssessmentInUse => "This assessment is used by session history and cannot be deleted. Archive it instead.".into(),
            ErrorCode::AssessmentDeleteFailed => "Unable to delete the assessment. No data was removed.".into(),
            ErrorCode::AssessmentArchiveFailed => "Unable to archive the assessment. Please try again.".into(),
            ErrorCode::StageTitleRequired => "Enter a stage title.".into(),
            ErrorCode::StageTypeInvalid => "Select a valid stage type.".into(),
            ErrorCode::StageTextInvalid => "Stage text contains unsupported characters or is too long.".into(),
            ErrorCode::StageDurationInvalid => "Enter a positive duration for this stage.".into(),
            ErrorCode::StageMediaInvalid => "The selected video is unavailable.".into(),
            ErrorCode::StageCueInvalid => "Select a supported cue.".into(),
            ErrorCode::StageReminderInvalid => "Review the interval reminder settings.".into(),
            ErrorCode::StageNotReady => "Configure this stage before starting the session.".into(),
            ErrorCode::SessionNotFound => "Session was not found.".into(),
            ErrorCode::SessionDeleteFailed => "Unable to delete the session. No data was removed.".into(),
            ErrorCode::ActiveSessionDeleteRequiresConfirmation => "This active session must be explicitly stopped before its history can be deleted.".into(),
            ErrorCode::CueAudioUnavailable => "Cue audio is unavailable. The presentation will continue.".into(),
            ErrorCode::CueAudioNotFound => "The configured cue file is unavailable. The presentation will continue.".into(),
            ErrorCode::CueAudioDecodeFailed => "The configured cue file could not be played. The presentation will continue.".into(),
            ErrorCode::CandidateDisplayNotReady => "The candidate display is still preparing. Please wait a moment.".into(),
            ErrorCode::ApplicationClosing => "The application is closing.".into(),
        };
        Self { code, message }
    }
}

pub type AppResult<T> = Result<T, AppError>;
