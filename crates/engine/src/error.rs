pub(crate) use sealed::{ExternalError, StdError};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EngineError {
    #[error(transparent)]
    Std(#[from] StdError),

    #[error(transparent)]
    External(#[from] ExternalError),

    #[error(transparent)]
    Crate(#[from] CrateError),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CrateError {
    #[error("General error: {0}")]
    General(&'static str),

    #[error("Lost device")]
    LostDevice,
}

/// sealed struct: todo macro crate?
mod sealed {
    #[derive(Debug, thiserror::Error)]
    pub enum StdError {
        #[error("{0}")]
        Io(#[from] std::io::Error),
    }

    #[derive(Debug, thiserror::Error)]
    pub enum ExternalError {
        #[error("{0}")]
        Ron(#[from] ron::de::SpannedError),

        #[error("{0}")]
        SerdeJson(#[from] serde_json::Error),

        #[error("{0}")]
        Wgpu(#[from] WgpuError),

        #[error("{0}")]
        Winit(#[from] WinitError),
    }

    #[derive(Debug, thiserror::Error)]
    pub enum WgpuError {
        #[error("{0}")]
        CreateSurfaceError(#[from] wgpu::CreateSurfaceError),

        #[error("{0}")]
        RequestAdapterError(#[from] wgpu::RequestAdapterError),

        #[error("{0}")]
        RequestDeviceError(#[from] wgpu::RequestDeviceError),
    }

    #[derive(Debug, thiserror::Error)]
    pub enum WinitError {
        #[error("{0}")]
        EventLoopError(#[from] winit::error::EventLoopError),

        #[error("{0}")]
        OsError(#[from] winit::error::OsError),
    }

    macro_rules! layer2_error_wgpu {
        ($($err:ty),*) => {
            $(
                impl From<$err> for crate::error::EngineError {
                    fn from(e: $err) -> Self {
                        crate::error::EngineError::External(ExternalError::Wgpu(e.into()))
                    }
                }
            )*
        };
    }
    macro_rules! layer2_error_winit {
        ($($err:ty),*) => {
            $(
                impl From<$err> for crate::error::EngineError {
                    fn from(e: $err) -> Self {
                        crate::error::EngineError::External(ExternalError::Winit(e.into()))
                    }
                }
            )*
        };
    }

    layer2_error_wgpu!(
        wgpu::CreateSurfaceError,
        wgpu::RequestAdapterError,
        wgpu::RequestDeviceError
    );
    layer2_error_winit!(winit::error::EventLoopError, winit::error::OsError);

    impl From<ron::de::SpannedError> for crate::error::EngineError {
        fn from(e: ron::de::SpannedError) -> Self {
            crate::error::EngineError::External(ExternalError::Ron(e))
        }
    }
}

pub type Result<T> = std::result::Result<T, EngineError>;
