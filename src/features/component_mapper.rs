use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ComponentMapping {
    pub version: String,
    pub standard: String,
    pub update_time: String,
    pub description: String,
    #[serde(default)]
    pub wildcard_mapping_rules: HashMap<String, WildcardRule>,
    #[serde(default)]
    pub chinese_layer_mapping: HashMap<String, ChineseLayerMapping>,
    pub components: Vec<Component>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WildcardRule {
    pub match_type: String,
    pub component_category: String,
    pub default_mapping: String,
    pub acoustic_note: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChineseLayerMapping {
    pub standard_code: String,
    pub component_type: String,
    #[serde(rename = "acoustic_attributes")]
    pub acoustic_attributes: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Component {
    pub gb_code: String,
    pub international_code: String,
    #[serde(default)]
    pub dxf_layer_alias: Vec<String>,
    pub chinese_name: String,
    pub category: String,
    pub attributes: HashMap<String, serde_json::Value>,
}

impl ComponentMapping {
    /// 从文件加载映射配置
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let mapping: ComponentMapping = serde_json::from_str(&content)?;
        Ok(mapping)
    }

    /// 根据图层名称匹配组件
    pub fn match_layer_to_component(&self, layer_name: &str) -> Option<&Component> {
        // 检查精确匹配
        for component in &self.components {
            if component.dxf_layer_alias.contains(&layer_name.to_string()) {
                return Some(component);
            }
        }

        // 检查通配符匹配
        for (pattern, rule) in &self.wildcard_mapping_rules {
            // 处理多个模式（用|分隔）
            let patterns: Vec<&str> = pattern.split('|').map(|s| s.trim()).collect();
            for p in patterns {
                // 转换通配符为正则表达式
                if p.contains('*') {
                    let regex_pattern = regex::escape(p).replace(r"\*", ".*");
                    if let Ok(regex) = regex::Regex::new(&regex_pattern) {
                        if regex.is_match(layer_name) {
                            // 返回匹配的默认组件
                            for component in &self.components {
                                if component.international_code == rule.default_mapping {
                                    return Some(component);
                                }
                            }
                        }
                    }
                } else if layer_name == p {
                    // 返回匹配的默认组件
                    for component in &self.components {
                        if component.international_code == rule.default_mapping {
                            return Some(component);
                        }
                    }
                }
            }
        }

        // 检查中文图层映射
        for (pattern, mapping) in &self.chinese_layer_mapping {
            // 检查多个模式（用|分隔）
            let patterns: Vec<&str> = pattern.split('|').map(|s| s.trim()).collect();
            for p in patterns {
                if p.contains('*') {
                    // 通配符模式
                    let regex_pattern = regex::escape(p).replace(r"\*", ".*");
                    if let Ok(regex) = regex::Regex::new(&regex_pattern) {
                        if regex.is_match(layer_name) {
                            // 返回匹配的默认组件
                            for component in &self.components {
                                if component.international_code == mapping.standard_code {
                                    return Some(component);
                                }
                            }
                        }
                    }
                } else {
                    // 精确匹配
                    if layer_name == p {
                        // 返回匹配的默认组件
                        for component in &self.components {
                            if component.international_code == mapping.standard_code {
                                return Some(component);
                            }
                        }
                    }
                }
            }
        }

        None
    }

    /// 检查图层是否表示座位
    pub fn is_seat_layer(&self, layer_name: &str) -> bool {
        // 首先尝试精确匹配组件映射
        if let Some(component) = self.match_layer_to_component(layer_name) {
            // 检查组件是否是座位相关的
            let seat_related_codes = [
                "FURN-OFF-CHAIR-HUMAN-LEATHER",  // 办公椅
                "FURN-GENERAL",                  // 通用家具
                "FURN-MOVABLE",                  // 活动家具
                "FURN-SEATING",                  // 专用座椅
                "FURN-CHAIR",                    // 椅子
                "FURN-DINING-CHAIR",             // 餐椅
                "FURN-ARMCHAIR",                 // 扶手椅
                "FURN-SOFA",                     // 沙发
                "FURN-BARSTOOL",                 // 吧台凳
                "FURN-RECEPTION-FURNITURE",      // 接待区家具
            ];

            if seat_related_codes.contains(&component.international_code.as_str()) {
                return true;
            }
        }

        // 如果组件映射中没有匹配，使用关键词匹配
        let lower_layer_name = layer_name.to_lowercase();

        // 检查常见的座椅相关关键词
        let seat_keywords = [
            "seat", "chair", "furniture", "furn", "sofa", "stool", "bench",
            "armchair", "couch", "recliner", "ottoman", "barstool",
            "dining", "desk", "office", "meeting", "conference",
            "waiting", "lobby", "reception", "cafeteria", "auditorium",
            "theater", "cinema", "classroom", "training", "workstation",
            "ergonomic", "swivel", "executive", "manager", "visitor",
            "highback", "lowback", "side", "accent", "lounge", "loveseat",
            "sectional", "daybed", "chaise", "rocking", "folding",
            "stacking", "plastic", "wooden", "metal", "leather", "fabric",
            "upholstered", "mesh", "task", "kneeling", "kitchen", "bar",
            "banquet", "ceremonial", "throne", "wheel", "ergo", "sit-stand",
            "standing", "perching", "saddle", "sitting", "seating",
            "fixture", "fitout", "reception-furniture", "bar-stool",
            "dining-chair", "office-chair", "meeting-room", "conference-table",
            "audience", "auditorium-seat", "theater-seat", "cinema-seat",
            "recliner-chair", "lounge-chair", "patio", "outdoor", "garden",
            "picnic", "folding-chair", "camping", "beach", "sun", "lawn",
            "porch", "terrace", "balcony", "deck", "veranda", "courtyard",
            "atrium", "foyer", "hall", "vestibule", "anteroom", "parlor",
            "study", "den", "library", "conservatory", "sunroom", "gazebo",
            "pavilion", "carport", "garage", "shed", "outbuilding", "annexe",
            "extension", "wing", "alcove", "bay-window", "window-seat",
            "window-sill", "window-ledges", "corner", "nook", "cranny",
            "recess", "embrasure", "reduit", "retreat", "sanctuary", "haven",
            "refuge", "shelter", "hideaway", "cozy", "snug", "cosy", "intimate",
            "private", "personal", "individual", "single", "solo", "lone",
            "solitary", "isolated", "remote", "secluded", "lonely", "deserted",
            "abandoned", "vacant", "empty", "unoccupied", "free", "available",
            "ready", "prepared", "set", "arranged", "organized", "planned",
            "scheduled", "booked", "reserved", "appointed", "designated", "assigned",
            "allocated", "allotted", "apportioned", "distributed", "shared",
            "communal", "common", "public", "general", "universal", "widespread",
            "prevalent", "rife", "rampant", "endemic", "epidemic", "pandemic",
            "ubiquitous", "omnipresent", "everywhere", "all-over", "throughout",
            "across", "around", "about", "nearby", "adjacent", "neighboring",
            "bordering", "contiguous", "touching", "connecting", "linking",
            "joining", "uniting", "combining", "merging", "blending", "mixing",
            "integrating", "incorporating", "including", "containing", "holding",
            "accommodating", "housing", "sheltering", "protecting", "guarding",
            "defending", "shielding", "covering", "overlaying", "topping",
            "crowning", "capping", "finishing", "completing", "ending", "closing",
            "terminating", "concluding", "finalizing", "wrapping", "sealing",
            "locking", "securing", "fastening", "fixing", "anchoring", "mooring",
            "berthing", "docking", "landing", "stopping", "halting", "ceasing",
            "pausing", "resting", "relaxing", "reposing", "lying", "reclining",
            "lounging", "slouching", "lolling", "lazing", "lolling", "sprawling",
            "spreading", "extending", "stretching", "reaching", "spanning",
            "bridging", "crossing", "traversing", "passing", "going", "moving",
            "traveling", "journeying", "voyaging", "sailing", "navigating",
            "steering", "piloting", "captaining", "commanding", "leading",
            "directing", "guiding", "steering", "maneuvering", "operating",
            "handling", "manipulating", "controlling", "governing", "managing",
            "administering", "overseeing", "supervising", "monitoring", "watching",
            "observing", "noticing", "seeing", "viewing", "examining", "inspecting",
            "checking", "verifying", "validating", "confirming", "affirming",
            "endorsing", "approving", "sanctioning", "ratifying", "authorizing",
            "permitting", "allowing", "granting", "giving", "providing", "supplying",
            "furnishing", "equipping", "fitting", "outfitting", "stocking",
            "provisioning"
        ];

        seat_keywords.iter().any(|&keyword| lower_layer_name.contains(keyword))
    }
}