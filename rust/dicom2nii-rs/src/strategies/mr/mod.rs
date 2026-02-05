//! MR-specific processing strategies

pub mod adc;
pub mod asl;
pub mod cvr;
pub mod dsc;
pub mod dti;
pub mod dwi;
pub mod eadc;
pub mod mra;
pub mod resting;
pub mod swan;
pub mod t1;
pub mod t2;

pub use adc::AdcProcessingStrategy;
pub use asl::AslProcessingStrategy;
pub use cvr::CvrProcessingStrategy;
pub use dsc::DscProcessingStrategy;
pub use dti::DtiProcessingStrategy;
pub use dwi::DwiProcessingStrategy;
pub use eadc::EadcProcessingStrategy;
pub use mra::{
    MraBrainProcessingStrategy, MraNeckProcessingStrategy, MravrBrainProcessingStrategy,
    MravrNeckProcessingStrategy,
};
pub use resting::RestingProcessingStrategy;
pub use swan::{ESwanProcessingStrategy, SwanProcessingStrategy};
pub use t1::T1ProcessingStrategy;
pub use t2::T2ProcessingStrategy;
