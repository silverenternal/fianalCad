use serde::{Deserialize, Serialize};
use glam::DVec2;

/// DVec2的序列化包装类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SerializableDVec2(f64, f64);

impl From<DVec2> for SerializableDVec2 {
    fn from(vec: DVec2) -> Self {
        SerializableDVec2(vec.x, vec.y)
    }
}

impl From<SerializableDVec2> for DVec2 {
    fn from(vec: SerializableDVec2) -> Self {
        DVec2::new(vec.0, vec.1)
    }
}

impl From<&DVec2> for SerializableDVec2 {
    fn from(vec: &DVec2) -> Self {
        SerializableDVec2(vec.x, vec.y)
    }
}

impl SerializableDVec2 {
    pub fn to_dvec2(&self) -> DVec2 {
        DVec2::new(self.0, self.1)
    }

    pub fn from_dvec2(vec: &DVec2) -> Self {
        SerializableDVec2(vec.x, vec.y)
    }
}

/// 场景文件格式定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneFile {
    /// 场景文件架构版本
    pub schema_version: String,
    /// 单位系统
    pub units: String,
    /// 坐标系统
    pub coordinate_system: String,
    /// 几何数据
    pub geometry: SceneGeometry,
    /// 边界材料映射
    pub boundaries: Vec<BoundaryMaterialAssignment>,
    /// 音源位置等
    pub sources: Vec<AudioSource>,
    /// 其他元数据
    pub metadata: SceneMetadata,
}

/// 场景几何数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneGeometry {
    /// 外边界点序列（闭合）
    pub outer_boundary: Vec<SerializableDVec2>,
    /// 洞点序列列表
    pub holes: Vec<Vec<SerializableDVec2>>,
}

/// 边界材料分配
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundaryMaterialAssignment {
    /// 边界段索引
    pub boundary_index: usize,
    /// 材料类型
    pub material: BoundaryMaterial,
}

/// 边界材料类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BoundaryMaterial {
    /// 硬墙
    HardWall,
    /// 吸声墙
    SoundAbsorbingWall,
    /// 开口
    Opening,
    /// 门
    Door,
    /// 自定义材料
    Custom(String),
}

/// 音源信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSource {
    /// 位置
    pub position: SerializableDVec2,
    /// 类型
    pub source_type: SourceType,
    /// 属性
    pub properties: std::collections::HashMap<String, serde_json::Value>,
}

/// 音源类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SourceType {
    /// 点声源
    PointSource,
    /// 线声源
    LineSource,
    /// 面声源
    SurfaceSource,
    /// 自定义类型
    Custom(String),
}

/// 场景元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SceneMetadata {
    /// 创建时间
    pub created_at: String,
    /// 修改时间
    pub modified_at: String,
    /// 创建者
    pub creator: String,
    /// 版本
    pub version: String,
    /// 处理参数
    pub processing_params: ProcessingParameters,
    /// 验证结果
    pub validation_results: Option<crate::validation::boundary_validator::ValidationResult>,
}

/// 处理参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingParameters {
    /// 几何清洗容差
    pub cleaning_tolerance: f64,
    /// 拓扑构建参数
    pub topology_params: TopologyParameters,
    /// 边界生成参数
    pub boundary_params: BoundaryGenerationParameters,
}

/// 拓扑参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopologyParameters {
    /// 节点合并容差
    pub node_merge_tolerance: f64,
    /// 边交叉检测容差
    pub edge_intersection_tolerance: f64,
}

/// 边界生成参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundaryGenerationParameters {
    /// 最小房间面积
    pub min_room_area: f64,
    /// 连接容差
    pub connection_tolerance: f64,
    /// 柱子半径阈值
    pub column_radius_threshold: f64,
}

/// 场景文件写入器
pub struct SceneWriter {
    /// 输出格式
    pub format: OutputFormat,
    /// 编码选项
    pub encoding_options: EncodingOptions,
}

/// 输出格式
#[derive(Debug, Clone)]
pub enum OutputFormat {
    /// JSON格式
    Json,
    /// 二进制格式
    Binary,
    /// 自定义格式
    Custom(String),
}

/// 编码选项
#[derive(Debug, Clone)]
pub struct EncodingOptions {
    /// 是否压缩
    pub compress: bool,
    /// 精度控制
    pub precision: usize,
    /// 格式化选项
    pub format_pretty: bool,
}

impl SceneWriter {
    /// 创建新的场景写入器
    pub fn new() -> Self {
        Self {
            format: OutputFormat::Json,
            encoding_options: EncodingOptions {
                compress: false,
                precision: 6,
                format_pretty: true,
            },
        }
    }

    /// 写入场景文件
    pub fn write_scene(&self, scene: &SceneFile, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        match self.format {
            OutputFormat::Json => self.write_json(scene, path)?,
            OutputFormat::Binary => self.write_binary(scene, path)?,
            OutputFormat::Custom(_) => return Err("Custom format not implemented".into()),
        }
        
        Ok(())
    }

    /// 以JSON格式写入
    fn write_json(&self, scene: &SceneFile, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let json_content = if self.encoding_options.format_pretty {
            serde_json::to_string_pretty(scene)?
        } else {
            serde_json::to_string(scene)?
        };
        
        std::fs::write(path, json_content)?;
        Ok(())
    }

    /// 以二进制格式写入
    fn write_binary(&self, scene: &SceneFile, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        let mut file = std::fs::File::create(path)?;

        // 写入schema版本长度和内容
        let schema_bytes = scene.schema_version.as_bytes();
        file.write_all(&(schema_bytes.len() as u32).to_le_bytes())?;
        file.write_all(schema_bytes)?;

        // 写入units长度和内容
        let units_bytes = scene.units.as_bytes();
        file.write_all(&(units_bytes.len() as u32).to_le_bytes())?;
        file.write_all(units_bytes)?;

        // 写入coordinate_system长度和内容
        let coord_bytes = scene.coordinate_system.as_bytes();
        file.write_all(&(coord_bytes.len() as u32).to_le_bytes())?;
        file.write_all(coord_bytes)?;

        // 写入geometry
        self.write_geometry_binary(&scene.geometry, &mut file)?;

        // 写入boundaries数量
        file.write_all(&(scene.boundaries.len() as u32).to_le_bytes())?;
        for boundary in &scene.boundaries {
            self.write_boundary_assignment_binary(boundary, &mut file)?;
        }

        // 写入sources数量
        file.write_all(&(scene.sources.len() as u32).to_le_bytes())?;
        for source in &scene.sources {
            self.write_audio_source_binary(source, &mut file)?;
        }

        // 写入metadata
        self.write_metadata_binary(&scene.metadata, &mut file)?;

        Ok(())
    }

    /// 写入几何数据的二进制格式
    fn write_geometry_binary(&self, geometry: &SceneGeometry, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        // 写入外边界点数量
        file.write_all(&(geometry.outer_boundary.len() as u32).to_le_bytes())?;
        for point in &geometry.outer_boundary {
            file.write_all(&point.0.to_le_bytes())?;
            file.write_all(&point.1.to_le_bytes())?;
        }

        // 写入洞的数量
        file.write_all(&(geometry.holes.len() as u32).to_le_bytes())?;
        for hole in &geometry.holes {
            file.write_all(&(hole.len() as u32).to_le_bytes())?;
            for point in hole {
                file.write_all(&point.0.to_le_bytes())?;
                file.write_all(&point.1.to_le_bytes())?;
            }
        }

        Ok(())
    }

    /// 写入边界材料分配的二进制格式
    fn write_boundary_assignment_binary(&self, assignment: &BoundaryMaterialAssignment, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        file.write_all(&(assignment.boundary_index as u32).to_le_bytes())?;
        self.write_boundary_material_binary(&assignment.material, file)?;

        Ok(())
    }

    /// 写入边界材料的二进制格式
    fn write_boundary_material_binary(&self, material: &BoundaryMaterial, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        match material {
            BoundaryMaterial::HardWall => file.write_all(&0u8.to_le_bytes())?,
            BoundaryMaterial::SoundAbsorbingWall => file.write_all(&1u8.to_le_bytes())?,
            BoundaryMaterial::Opening => file.write_all(&2u8.to_le_bytes())?,
            BoundaryMaterial::Door => file.write_all(&3u8.to_le_bytes())?,
            BoundaryMaterial::Custom(s) => {
                file.write_all(&4u8.to_le_bytes())?;
                let custom_bytes = s.as_bytes();
                file.write_all(&(custom_bytes.len() as u32).to_le_bytes())?;
                file.write_all(custom_bytes)?;
            }
        }

        Ok(())
    }

    /// 写入音频源的二进制格式
    fn write_audio_source_binary(&self, source: &AudioSource, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        // 写入位置
        file.write_all(&source.position.0.to_le_bytes())?;
        file.write_all(&source.position.1.to_le_bytes())?;

        // 写入源类型
        match &source.source_type {
            SourceType::PointSource => file.write_all(&0u8.to_le_bytes())?,
            SourceType::LineSource => file.write_all(&1u8.to_le_bytes())?,
            SourceType::SurfaceSource => file.write_all(&2u8.to_le_bytes())?,
            SourceType::Custom(s) => {
                file.write_all(&3u8.to_le_bytes())?;
                let custom_bytes = s.as_bytes();
                file.write_all(&(custom_bytes.len() as u32).to_le_bytes())?;
                file.write_all(custom_bytes)?;
            }
        }

        // 写入属性数量
        file.write_all(&(source.properties.len() as u32).to_le_bytes())?;
        for (key, value) in &source.properties {
            let key_bytes = key.as_bytes();
            file.write_all(&(key_bytes.len() as u32).to_le_bytes())?;
            file.write_all(key_bytes)?;

            let value_str = value.to_string();
            let value_bytes = value_str.as_bytes();
            file.write_all(&(value_bytes.len() as u32).to_le_bytes())?;
            file.write_all(value_bytes)?;
        }

        Ok(())
    }

    /// 写入元数据的二进制格式
    fn write_metadata_binary(&self, metadata: &SceneMetadata, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        // 写入created_at
        let created_bytes = metadata.created_at.as_bytes();
        file.write_all(&(created_bytes.len() as u32).to_le_bytes())?;
        file.write_all(created_bytes)?;

        // 写入modified_at
        let modified_bytes = metadata.modified_at.as_bytes();
        file.write_all(&(modified_bytes.len() as u32).to_le_bytes())?;
        file.write_all(modified_bytes)?;

        // 写入creator
        let creator_bytes = metadata.creator.as_bytes();
        file.write_all(&(creator_bytes.len() as u32).to_le_bytes())?;
        file.write_all(creator_bytes)?;

        // 写入version
        let version_bytes = metadata.version.as_bytes();
        file.write_all(&(version_bytes.len() as u32).to_le_bytes())?;
        file.write_all(version_bytes)?;

        // 写入processing_params
        self.write_processing_params_binary(&metadata.processing_params, file)?;

        // 写入validation_results (如果存在)
        if let Some(_validation_result) = &metadata.validation_results {
            file.write_all(&1u8.to_le_bytes())?; // 标记存在
            // 注意：这里我们不实现validation_result的二进制序列化，因为它可能很复杂
            // 在实际实现中，你可能需要为ValidationResult实现二进制序列化
        } else {
            file.write_all(&0u8.to_le_bytes())?; // 标记不存在
        }

        Ok(())
    }

    /// 写入处理参数的二进制格式
    fn write_processing_params_binary(&self, params: &ProcessingParameters, file: &mut std::fs::File) -> Result<(), Box<dyn std::error::Error>> {
        use std::io::Write;

        file.write_all(&params.cleaning_tolerance.to_le_bytes())?;

        // 写入topology_params
        file.write_all(&params.topology_params.node_merge_tolerance.to_le_bytes())?;
        file.write_all(&params.topology_params.edge_intersection_tolerance.to_le_bytes())?;

        // 写入boundary_params
        file.write_all(&params.boundary_params.min_room_area.to_le_bytes())?;
        file.write_all(&params.boundary_params.connection_tolerance.to_le_bytes())?;
        file.write_all(&params.boundary_params.column_radius_threshold.to_le_bytes())?;

        Ok(())
    }

    /// 设置输出格式
    pub fn set_format(&mut self, format: OutputFormat) {
        self.format = format;
    }

    /// 设置编码选项
    pub fn set_encoding_options(&mut self, options: EncodingOptions) {
        self.encoding_options = options;
    }
}

/// 场景文件读取器
pub struct SceneReader {
    /// 输入格式
    pub format: InputFormat,
}

/// 输入格式
#[derive(Debug, Clone)]
pub enum InputFormat {
    /// JSON格式
    Json,
    /// 二进制格式
    Binary,
    /// 自定义格式
    Custom(String),
}

impl SceneReader {
    /// 创建新的场景读取器
    pub fn new() -> Self {
        Self {
            format: InputFormat::Json,
        }
    }

    /// 读取场景文件
    pub fn read_scene(&self, path: &str) -> Result<SceneFile, Box<dyn std::error::Error>> {
        match self.format {
            InputFormat::Json => self.read_json(path),
            InputFormat::Binary => self.read_binary(path),
            InputFormat::Custom(_) => Err("Custom format not implemented".into()),
        }
    }

    /// 从JSON读取
    fn read_json(&self, path: &str) -> Result<SceneFile, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let scene: SceneFile = serde_json::from_str(&content)?;
        Ok(scene)
    }

    /// 从二进制读取
    fn read_binary(&self, path: &str) -> Result<SceneFile, Box<dyn std::error::Error>> {
        use std::io::Read;

        let mut file = std::fs::File::open(path)?;

        // 读取schema版本
        let mut schema_len_bytes = [0u8; 4];
        file.read_exact(&mut schema_len_bytes)?;
        let schema_len = u32::from_le_bytes(schema_len_bytes) as usize;
        let mut schema_bytes = vec![0u8; schema_len];
        file.read_exact(&mut schema_bytes)?;
        let schema_version = String::from_utf8(schema_bytes)?;

        // 读取units
        let mut units_len_bytes = [0u8; 4];
        file.read_exact(&mut units_len_bytes)?;
        let units_len = u32::from_le_bytes(units_len_bytes) as usize;
        let mut units_bytes = vec![0u8; units_len];
        file.read_exact(&mut units_bytes)?;
        let units = String::from_utf8(units_bytes)?;

        // 读取coordinate_system
        let mut coord_len_bytes = [0u8; 4];
        file.read_exact(&mut coord_len_bytes)?;
        let coord_len = u32::from_le_bytes(coord_len_bytes) as usize;
        let mut coord_bytes = vec![0u8; coord_len];
        file.read_exact(&mut coord_bytes)?;
        let coordinate_system = String::from_utf8(coord_bytes)?;

        // 读取geometry
        let geometry = self.read_geometry_binary(&mut file)?;

        // 读取boundaries
        let mut boundaries_len_bytes = [0u8; 4];
        file.read_exact(&mut boundaries_len_bytes)?;
        let boundaries_len = u32::from_le_bytes(boundaries_len_bytes) as usize;
        let mut boundaries = Vec::with_capacity(boundaries_len);
        for _ in 0..boundaries_len {
            boundaries.push(self.read_boundary_assignment_binary(&mut file)?);
        }

        // 读取sources
        let mut sources_len_bytes = [0u8; 4];
        file.read_exact(&mut sources_len_bytes)?;
        let sources_len = u32::from_le_bytes(sources_len_bytes) as usize;
        let mut sources = Vec::with_capacity(sources_len);
        for _ in 0..sources_len {
            sources.push(self.read_audio_source_binary(&mut file)?);
        }

        // 读取metadata
        let metadata = self.read_metadata_binary(&mut file)?;

        Ok(SceneFile {
            schema_version,
            units,
            coordinate_system,
            geometry,
            boundaries,
            sources,
            metadata,
        })
    }

    /// 读取几何数据的二进制格式
    fn read_geometry_binary(&self, file: &mut std::fs::File) -> Result<SceneGeometry, Box<dyn std::error::Error>> {
        use std::io::Read;

        // 读取外边界点数量
        let mut outer_count_bytes = [0u8; 4];
        file.read_exact(&mut outer_count_bytes)?;
        let outer_count = u32::from_le_bytes(outer_count_bytes) as usize;

        let mut outer_boundary = Vec::with_capacity(outer_count);
        for _ in 0..outer_count {
            let mut x_bytes = [0u8; 8];
            let mut y_bytes = [0u8; 8];
            file.read_exact(&mut x_bytes)?;
            file.read_exact(&mut y_bytes)?;
            let x = f64::from_le_bytes(x_bytes);
            let y = f64::from_le_bytes(y_bytes);
            outer_boundary.push(SerializableDVec2(x, y));
        }

        // 读取洞的数量
        let mut holes_count_bytes = [0u8; 4];
        file.read_exact(&mut holes_count_bytes)?;
        let holes_count = u32::from_le_bytes(holes_count_bytes) as usize;

        let mut holes = Vec::with_capacity(holes_count);
        for _ in 0..holes_count {
            let mut hole_count_bytes = [0u8; 4];
            file.read_exact(&mut hole_count_bytes)?;
            let hole_count = u32::from_le_bytes(hole_count_bytes) as usize;

            let mut hole = Vec::with_capacity(hole_count);
            for _ in 0..hole_count {
                let mut x_bytes = [0u8; 8];
                let mut y_bytes = [0u8; 8];
                file.read_exact(&mut x_bytes)?;
                file.read_exact(&mut y_bytes)?;
                let x = f64::from_le_bytes(x_bytes);
                let y = f64::from_le_bytes(y_bytes);
                hole.push(SerializableDVec2(x, y));
            }
            holes.push(hole);
        }

        Ok(SceneGeometry {
            outer_boundary,
            holes,
        })
    }

    /// 读取边界材料分配的二进制格式
    fn read_boundary_assignment_binary(&self, file: &mut std::fs::File) -> Result<BoundaryMaterialAssignment, Box<dyn std::error::Error>> {
        use std::io::Read;

        let mut index_bytes = [0u8; 4];
        file.read_exact(&mut index_bytes)?;
        let boundary_index = u32::from_le_bytes(index_bytes) as usize;

        let material = self.read_boundary_material_binary(file)?;

        Ok(BoundaryMaterialAssignment {
            boundary_index,
            material,
        })
    }

    /// 读取边界材料的二进制格式
    fn read_boundary_material_binary(&self, file: &mut std::fs::File) -> Result<BoundaryMaterial, Box<dyn std::error::Error>> {
        use std::io::Read;

        let mut type_byte = [0u8; 1];
        file.read_exact(&mut type_byte)?;
        let material_type = type_byte[0];

        match material_type {
            0 => Ok(BoundaryMaterial::HardWall),
            1 => Ok(BoundaryMaterial::SoundAbsorbingWall),
            2 => Ok(BoundaryMaterial::Opening),
            3 => Ok(BoundaryMaterial::Door),
            4 => {
                let mut len_bytes = [0u8; 4];
                file.read_exact(&mut len_bytes)?;
                let len = u32::from_le_bytes(len_bytes) as usize;
                let mut custom_bytes = vec![0u8; len];
                file.read_exact(&mut custom_bytes)?;
                let custom = String::from_utf8(custom_bytes)?;
                Ok(BoundaryMaterial::Custom(custom))
            }
            _ => Err("Invalid boundary material type".into()),
        }
    }

    /// 读取音频源的二进制格式
    fn read_audio_source_binary(&self, file: &mut std::fs::File) -> Result<AudioSource, Box<dyn std::error::Error>> {
        use std::io::Read;

        // 读取位置
        let mut x_bytes = [0u8; 8];
        let mut y_bytes = [0u8; 8];
        file.read_exact(&mut x_bytes)?;
        file.read_exact(&mut y_bytes)?;
        let x = f64::from_le_bytes(x_bytes);
        let y = f64::from_le_bytes(y_bytes);
        let position = SerializableDVec2(x, y);

        // 读取源类型
        let mut type_byte = [0u8; 1];
        file.read_exact(&mut type_byte)?;
        let source_type = match type_byte[0] {
            0 => SourceType::PointSource,
            1 => SourceType::LineSource,
            2 => SourceType::SurfaceSource,
            3 => {
                let mut len_bytes = [0u8; 4];
                file.read_exact(&mut len_bytes)?;
                let len = u32::from_le_bytes(len_bytes) as usize;
                let mut custom_bytes = vec![0u8; len];
                file.read_exact(&mut custom_bytes)?;
                let custom = String::from_utf8(custom_bytes)?;
                SourceType::Custom(custom)
            }
            _ => return Err("Invalid source type".into()),
        };

        // 读取属性数量
        let mut props_count_bytes = [0u8; 4];
        file.read_exact(&mut props_count_bytes)?;
        let props_count = u32::from_le_bytes(props_count_bytes) as usize;

        let mut properties = std::collections::HashMap::new();
        for _ in 0..props_count {
            // 读取键
            let mut key_len_bytes = [0u8; 4];
            file.read_exact(&mut key_len_bytes)?;
            let key_len = u32::from_le_bytes(key_len_bytes) as usize;
            let mut key_bytes = vec![0u8; key_len];
            file.read_exact(&mut key_bytes)?;
            let key = String::from_utf8(key_bytes)?;

            // 读取值
            let mut val_len_bytes = [0u8; 4];
            file.read_exact(&mut val_len_bytes)?;
            let val_len = u32::from_le_bytes(val_len_bytes) as usize;
            let mut val_bytes = vec![0u8; val_len];
            file.read_exact(&mut val_bytes)?;
            let val_str = String::from_utf8(val_bytes)?;
            let value: serde_json::Value = serde_json::from_str(&val_str)?;

            properties.insert(key, value);
        }

        Ok(AudioSource {
            position,
            source_type,
            properties,
        })
    }

    /// 读取元数据的二进制格式
    fn read_metadata_binary(&self, file: &mut std::fs::File) -> Result<SceneMetadata, Box<dyn std::error::Error>> {
        use std::io::Read;

        // 读取created_at
        let mut created_len_bytes = [0u8; 4];
        file.read_exact(&mut created_len_bytes)?;
        let created_len = u32::from_le_bytes(created_len_bytes) as usize;
        let mut created_bytes = vec![0u8; created_len];
        file.read_exact(&mut created_bytes)?;
        let created_at = String::from_utf8(created_bytes)?;

        // 读取modified_at
        let mut modified_len_bytes = [0u8; 4];
        file.read_exact(&mut modified_len_bytes)?;
        let modified_len = u32::from_le_bytes(modified_len_bytes) as usize;
        let mut modified_bytes = vec![0u8; modified_len];
        file.read_exact(&mut modified_bytes)?;
        let modified_at = String::from_utf8(modified_bytes)?;

        // 读取creator
        let mut creator_len_bytes = [0u8; 4];
        file.read_exact(&mut creator_len_bytes)?;
        let creator_len = u32::from_le_bytes(creator_len_bytes) as usize;
        let mut creator_bytes = vec![0u8; creator_len];
        file.read_exact(&mut creator_bytes)?;
        let creator = String::from_utf8(creator_bytes)?;

        // 读取version
        let mut version_len_bytes = [0u8; 4];
        file.read_exact(&mut version_len_bytes)?;
        let version_len = u32::from_le_bytes(version_len_bytes) as usize;
        let mut version_bytes = vec![0u8; version_len];
        file.read_exact(&mut version_bytes)?;
        let version = String::from_utf8(version_bytes)?;

        // 读取processing_params
        let processing_params = self.read_processing_params_binary(file)?;

        // 读取validation_results (如果存在)
        let mut validation_exists_byte = [0u8; 1];
        file.read_exact(&mut validation_exists_byte)?;
        let validation_results = if validation_exists_byte[0] == 1 {
            // 在实际实现中，你可能需要为ValidationResult实现二进制反序列化
            // 这里我们暂时返回None
            None
        } else {
            None
        };

        Ok(SceneMetadata {
            created_at,
            modified_at,
            creator,
            version,
            processing_params,
            validation_results,
        })
    }

    /// 读取处理参数的二进制格式
    fn read_processing_params_binary(&self, file: &mut std::fs::File) -> Result<ProcessingParameters, Box<dyn std::error::Error>> {
        use std::io::Read;

        let mut cleaning_tol_bytes = [0u8; 8];
        file.read_exact(&mut cleaning_tol_bytes)?;
        let cleaning_tolerance = f64::from_le_bytes(cleaning_tol_bytes);

        // 读取topology_params
        let mut node_merge_tol_bytes = [0u8; 8];
        file.read_exact(&mut node_merge_tol_bytes)?;
        let node_merge_tolerance = f64::from_le_bytes(node_merge_tol_bytes);

        let mut edge_int_tol_bytes = [0u8; 8];
        file.read_exact(&mut edge_int_tol_bytes)?;
        let edge_intersection_tolerance = f64::from_le_bytes(edge_int_tol_bytes);

        // 读取boundary_params
        let mut min_room_area_bytes = [0u8; 8];
        file.read_exact(&mut min_room_area_bytes)?;
        let min_room_area = f64::from_le_bytes(min_room_area_bytes);

        let mut conn_tol_bytes = [0u8; 8];
        file.read_exact(&mut conn_tol_bytes)?;
        let connection_tolerance = f64::from_le_bytes(conn_tol_bytes);

        let mut col_rad_thresh_bytes = [0u8; 8];
        file.read_exact(&mut col_rad_thresh_bytes)?;
        let column_radius_threshold = f64::from_le_bytes(col_rad_thresh_bytes);

        Ok(ProcessingParameters {
            cleaning_tolerance,
            topology_params: TopologyParameters {
                node_merge_tolerance,
                edge_intersection_tolerance,
            },
            boundary_params: BoundaryGenerationParameters {
                min_room_area,
                connection_tolerance,
                column_radius_threshold,
            },
        })
    }

    /// 设置输入格式
    pub fn set_format(&mut self, format: InputFormat) {
        self.format = format;
    }
}

impl Default for SceneWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for SceneReader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_scene_file_creation() {
        let scene = SceneFile {
            schema_version: "1.0".to_string(),
            units: "mm".to_string(),
            coordinate_system: "right-handed".to_string(),
            geometry: SceneGeometry {
                outer_boundary: vec![
                    SerializableDVec2::from(DVec2::new(0.0, 0.0)),
                    SerializableDVec2::from(DVec2::new(1000.0, 0.0)),
                    SerializableDVec2::from(DVec2::new(1000.0, 1000.0)),
                    SerializableDVec2::from(DVec2::new(0.0, 1000.0)),
                ],
                holes: vec![
                    vec![
                        SerializableDVec2::from(DVec2::new(200.0, 200.0)),
                        SerializableDVec2::from(DVec2::new(300.0, 200.0)),
                        SerializableDVec2::from(DVec2::new(300.0, 300.0)),
                        SerializableDVec2::from(DVec2::new(200.0, 300.0)),
                    ]
                ],
            },
            boundaries: vec![
                BoundaryMaterialAssignment {
                    boundary_index: 0,
                    material: BoundaryMaterial::HardWall,
                }
            ],
            sources: vec![
                AudioSource {
                    position: SerializableDVec2::from(DVec2::new(500.0, 500.0)),
                    source_type: SourceType::PointSource,
                    properties: std::collections::HashMap::new(),
                }
            ],
            metadata: SceneMetadata {
                created_at: "2023-01-01T00:00:00Z".to_string(),
                modified_at: "2023-01-01T00:00:00Z".to_string(),
                creator: "Test".to_string(),
                version: "1.0".to_string(),
                processing_params: ProcessingParameters {
                    cleaning_tolerance: 0.1,
                    topology_params: TopologyParameters {
                        node_merge_tolerance: 0.1,
                        edge_intersection_tolerance: 0.1,
                    },
                    boundary_params: BoundaryGenerationParameters {
                        min_room_area: 1000.0,
                        connection_tolerance: 0.1,
                        column_radius_threshold: 100.0,
                    },
                },
                validation_results: None,
            },
        };

        assert_eq!(scene.schema_version, "1.0");
        assert_eq!(scene.geometry.outer_boundary.len(), 4);
        assert_eq!(scene.geometry.holes.len(), 1);
    }

    #[test]
    fn test_scene_writer_reader_integration() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test_scene.json");

        // 创建测试场景
        let scene = SceneFile {
            schema_version: "1.0".to_string(),
            units: "mm".to_string(),
            coordinate_system: "right-handed".to_string(),
            geometry: SceneGeometry {
                outer_boundary: vec![
                    SerializableDVec2::from(DVec2::new(0.0, 0.0)),
                    SerializableDVec2::from(DVec2::new(1000.0, 0.0)),
                    SerializableDVec2::from(DVec2::new(1000.0, 1000.0)),
                    SerializableDVec2::from(DVec2::new(0.0, 1000.0)),
                ],
                holes: vec![],
            },
            boundaries: vec![
                BoundaryMaterialAssignment {
                    boundary_index: 0,
                    material: BoundaryMaterial::HardWall,
                }
            ],
            sources: vec![
                AudioSource {
                    position: SerializableDVec2::from(DVec2::new(500.0, 500.0)),
                    source_type: SourceType::PointSource,
                    properties: std::collections::HashMap::new(),
                }
            ],
            metadata: SceneMetadata {
                created_at: "2023-01-01T00:00:00Z".to_string(),
                modified_at: "2023-01-01T00:00:00Z".to_string(),
                creator: "Test".to_string(),
                version: "1.0".to_string(),
                processing_params: ProcessingParameters {
                    cleaning_tolerance: 0.1,
                    topology_params: TopologyParameters {
                        node_merge_tolerance: 0.1,
                        edge_intersection_tolerance: 0.1,
                    },
                    boundary_params: BoundaryGenerationParameters {
                        min_room_area: 1000.0,
                        connection_tolerance: 0.1,
                        column_radius_threshold: 100.0,
                    },
                },
                validation_results: None,
            },
        };

        // 写入场景文件
        let writer = SceneWriter::new();
        writer.write_scene(&scene, file_path.to_str().unwrap()).unwrap();

        // 读取场景文件
        let reader = SceneReader::new();
        let read_scene = reader.read_scene(file_path.to_str().unwrap()).unwrap();

        // 验证读取的场景
        assert_eq!(read_scene.schema_version, scene.schema_version);
        assert_eq!(read_scene.units, scene.units);
        assert_eq!(read_scene.geometry.outer_boundary.len(), scene.geometry.outer_boundary.len());
        assert_eq!(read_scene.boundaries.len(), scene.boundaries.len());
        assert_eq!(read_scene.sources.len(), scene.sources.len());

        // 清理临时文件
        fs::remove_file(file_path).unwrap();
    }

    #[test]
    fn test_scene_writer_creation() {
        let writer = SceneWriter::new();
        assert!(matches!(writer.format, OutputFormat::Json));
        assert!(!writer.encoding_options.compress);
        assert_eq!(writer.encoding_options.precision, 6);
        assert!(writer.encoding_options.format_pretty);
    }

    #[test]
    fn test_scene_reader_creation() {
        let reader = SceneReader::new();
        assert!(matches!(reader.format, InputFormat::Json));
    }
}