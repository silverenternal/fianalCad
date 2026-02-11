use crate::io::reader::dxf_reader::DxfReader;
use crate::core::document::Document;
use crate::utils::error::{CadResult};

#[derive(Debug, Clone)]
pub enum ProcessingErrorType {
    ParseError,
    ValidationError,
    TransformationError,
    GeometryError,
}

#[derive(Debug, Clone)]
pub enum ErrorSeverity {
    Warning,
    Error,
    Fatal,
}

#[derive(Debug)]
pub struct ProcessingStats {
    pub total_entities: usize,
    pub processed_entities: usize,
    pub error_count: usize,
    pub warning_count: usize,
    pub processing_time_ms: u128,
}

#[derive(Debug)]
pub struct EnterpriseDxfProcessor {
    pub stats: ProcessingStats,
    pub errors: Vec<(ProcessingErrorType, String, Option<u32>, ErrorSeverity)>,
}

impl EnterpriseDxfProcessor {
    pub fn new() -> Self {
        Self {
            stats: ProcessingStats {
                total_entities: 0,
                processed_entities: 0,
                error_count: 0,
                warning_count: 0,
                processing_time_ms: 0,
            },
            errors: Vec::new(),
        }
    }

    pub fn process_dxf_file(&mut self, file_path: &str) -> CadResult<Document> {
        // 使用标准的DXF读取器读取文件
        let doc = DxfReader::read_file(file_path)?;
        
        // 更新统计信息
        self.stats.total_entities = doc.layers().values().map(|l| l.entities().len()).sum();
        
        // 执行后处理步骤
        let mut processed_doc = doc;
        self.validate_geometries(&mut processed_doc)?;
        self.repair_geometries(&mut processed_doc)?;
        self.transform_coordinates(&mut processed_doc)?;
        
        Ok(processed_doc)
    }

    fn validate_geometries(&mut self, _doc: &mut Document) -> CadResult<()> {
        // 简单的验证逻辑
        Ok(())
    }

    fn repair_geometries(&mut self, _doc: &mut Document) -> CadResult<()> {
        // 简单的修复逻辑
        Ok(())
    }

    fn transform_coordinates(&mut self, _doc: &mut Document) -> CadResult<()> {
        // 简单的坐标转换逻辑
        Ok(())
    }

    pub fn log_error(&mut self, error_type: ProcessingErrorType, message: String, line_number: Option<u32>, severity: ErrorSeverity) {
        let msg_clone = message.clone(); // 创建消息的克隆
        self.errors.push((error_type, message, line_number, severity.clone()));
        
        match severity {
            ErrorSeverity::Warning => {
                self.stats.warning_count += 1;
                eprintln!("警告: {}: {}", line_number.map(|n| n.to_string()).unwrap_or_default(), msg_clone);
            },
            ErrorSeverity::Error => {
                self.stats.error_count += 1;
                eprintln!("错误: {}: {}", line_number.map(|n| n.to_string()).unwrap_or_default(), msg_clone);
            },
            ErrorSeverity::Fatal => {
                eprintln!("致命错误: {}: {}", line_number.map(|n| n.to_string()).unwrap_or_default(), msg_clone);
            },
        }
    }

    fn should_include_entity_type(&self, _entity_type: &str) -> bool {
        // 简单的过滤逻辑
        true
    }
}

impl Default for EnterpriseDxfProcessor {
    fn default() -> Self {
        Self::new()
    }
}