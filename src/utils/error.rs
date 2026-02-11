//! Error types for the CAD application
//!
//! Defines all possible error conditions in the CAD application

use thiserror::Error;

/// Global CAD error type, centralizing all possible errors in the application
#[derive(Error, Debug)]
pub enum CadError {
    /// IO related errors
    #[error("IO错误: {0}")]
    IoError(#[from] std::io::Error),

    /// Parsing related errors (e.g., DXF file parsing)
    #[error("解析错误: {0}")]
    ParseError(String),

    /// Layer not found error
    #[error("图层 '{0}' 不存在")]
    LayerNotFound(String),

    /// Layer already exists error
    #[error("图层 '{0}' 已存在")]
    LayerAlreadyExists(String),

    /// Geometry calculation errors (e.g., division by zero, no intersection)
    #[error("几何计算错误: {0}")]
    GeometryError(String),

    /// Configuration errors
    #[error("配置错误: {0}")]
    ConfigError(String),

    /// Entity ID duplicate error
    #[error("实体ID '{0}' 已存在")]
    EntityIdDuplicate(String),

    /// Unsupported operation error
    #[error("不支持的操作: {0}")]
    UnsupportedOperation(String),

    /// Operation not supported error
    #[error("操作不被支持: {0}")]
    OperationNotSupported(String),

    /// Invalid entity error
    #[error("无效实体: {0}")]
    InvalidEntity(String),

    /// Unsupported format error
    #[error("不支持的格式: {0}")]
    UnsupportedFormat(String),

    /// Entity not found error
    #[error("实体 '{0}' 未找到")]
    EntityNotFound(String),

    /// Entity not selected error
    #[error("实体 '{0}' 未被选中")]
    EntityNotSelected(String),

    /// Max selection count reached error
    #[error("达到最大选择数量: {0}")]
    MaxSelectionCountReached(usize),

    /// No undo available error
    #[error("无可撤销的操作")]
    NoUndoAvailable,

    /// Invalid transformation error
    #[error("无效变换: {0}")]
    InvalidTransformation(String),

    /// Not implemented error
    #[error("功能未实现: {0}")]
    NotImplemented(String),

    /// Invalid layer name error
    #[error("无效图层名称: {0}")]
    InvalidLayerName(String),

    /// Duplicate entity error
    #[error("重复实体: {0}")]
    DuplicateEntity(String),

    /// Invalid parameter error
    #[error("无效参数: {0}")]
    InvalidParameter(String),

    /// Constraint violation error
    #[error("约束违反: {0}")]
    ConstraintViolation(String),

    /// Group already exists error
    #[error("组 '{0}' 已存在")]
    GroupAlreadyExists(String),

    /// Group not found error
    #[error("组 '{0}' 未找到")]
    GroupNotFound(String),

    /// File too large error
    #[error("文件过大: {0} bytes, max allowed: {1} bytes")]
    FileTooLarge(u64, u64),

    /// Operation cancelled error
    #[error("操作已取消")]
    OperationCancelled,

    /// Coordinate error
    #[error("坐标错误: {0}")]
    CoordinateError(String),
}

/// Common result type for CAD operations
pub type CadResult<T> = Result<T, CadError>;