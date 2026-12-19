use airust::{AgentError, IndexError, MatchError, SearchError};

#[test]
fn closed_error_types_keep_their_variants_in_the_0_6_line() {
    let agent = |error: AgentError| match error {
        AgentError::NoMatchError => 0,
        AgentError::NoTrainingDataError => 1,
        AgentError::TrainingError(_) => 2,
        AgentError::InvalidInputError(_) => 3,
        AgentError::InternalError(_) => 4,
        AgentError::IoError(_) => 5,
        AgentError::SerializationError(_) => 6,
        AgentError::IndexOutOfBounds(_) => 7,
    };
    assert_eq!(agent(AgentError::IndexOutOfBounds(3)), 7);
    let index = |error: IndexError| match error {
        IndexError::EmptyId => 0,
        IndexError::EmptyText(_) => 1,
        IndexError::DuplicateId(_) => 2,
        IndexError::UnknownId(_) => 3,
        IndexError::Json(_) => 4,
    };
    assert_eq!(index(IndexError::UnknownId("x".into())), 3);
    let SearchError = SearchError;
    let MatchError = MatchError;
    #[cfg(feature = "execution")]
    {
        let airust::execution::ProgressError = airust::execution::ProgressError;
    }
    #[cfg(feature = "memory")]
    {
        use airust::memory::MemoryError;
        let memory = |error: MemoryError| match error {
            MemoryError::Version(_) => 0,
            MemoryError::Invalid(_) => 1,
            MemoryError::Limit(_) => 2,
            MemoryError::Rejected(_) => 3,
            MemoryError::InvalidData(_) => 4,
            MemoryError::UnsupportedVersion(_) => 5,
            MemoryError::InputLimit => 6,
            MemoryError::Json(_) => 7,
        };
        assert_eq!(memory(MemoryError::InputLimit), 6);
    }
    #[cfg(feature = "pdf")]
    {
        use airust::pdf_loader::PdfError;
        let pdf = |error: PdfError| match error {
            PdfError::IoError(_) => 0,
            PdfError::PdfError(_) => 1,
            PdfError::InvalidPath(_) => 2,
            PdfError::InvalidConfig(_) => 3,
        };
        assert_eq!(pdf(PdfError::InvalidConfig(String::new())), 3);
    }
}
