use iced::Color;
use core_data::HighwayType;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StyleConfig {
    pub highway_colors: HashMap<String, [f32; 3]>,
    pub lane_width_scaling: bool,
    pub speed_limit_colors: bool,
    pub base_stroke_width: f32,
}

impl Default for StyleConfig {
    fn default() -> Self {
        let mut highway_colors = HashMap::new();
        highway_colors.insert("motorway".to_string(), [0.9, 0.4, 0.4]);      // Red
        highway_colors.insert("trunk".to_string(), [1.0, 0.6, 0.2]);        // Orange
        highway_colors.insert("primary".to_string(), [1.0, 0.8, 0.3]);      // Yellow
        highway_colors.insert("secondary".to_string(), [0.4, 0.8, 0.4]);    // Green
        highway_colors.insert("tertiary".to_string(), [0.6, 0.6, 0.9]);     // Light Blue
        highway_colors.insert("residential".to_string(), [0.8, 0.8, 0.8]);  // Light Gray
        highway_colors.insert("service".to_string(), [0.6, 0.6, 0.6]);      // Gray
        highway_colors.insert("footway".to_string(), [0.5, 0.3, 0.1]);      // Brown
        highway_colors.insert("cycleway".to_string(), [0.2, 0.6, 0.8]);     // Blue
        highway_colors.insert("path".to_string(), [0.4, 0.5, 0.3]);         // Dark Green
        highway_colors.insert("track".to_string(), [0.7, 0.5, 0.3]);        // Tan
        highway_colors.insert("other".to_string(), [0.5, 0.5, 0.5]);        // Medium Gray
        
        Self {
            highway_colors,
            lane_width_scaling: true,
            speed_limit_colors: false,
            base_stroke_width: 2.0,
        }
    }
}

impl StyleConfig {
    pub fn get_highway_color(&self, highway_type: &HighwayType) -> Color {
        let key = match highway_type {
            HighwayType::Motorway => "motorway",
            HighwayType::Trunk => "trunk",
            HighwayType::Primary => "primary",
            HighwayType::Secondary => "secondary",
            HighwayType::Tertiary => "tertiary",
            HighwayType::Residential => "residential",
            HighwayType::Service => "service",
            HighwayType::Footway => "footway",
            HighwayType::Cycleway => "cycleway",
            HighwayType::Path => "path",
            HighwayType::Track => "track",
            HighwayType::Other(_) => "other",
        };
        
        if let Some(rgb) = self.highway_colors.get(key) {
            Color::from_rgb(rgb[0], rgb[1], rgb[2])
        } else {
            Color::from_rgb(0.5, 0.5, 0.5) // Default gray
        }
    }
    
    pub fn get_stroke_width(&self, highway_type: &HighwayType) -> f32 {
        let base_width = self.base_stroke_width;
        
        match highway_type {
            HighwayType::Motorway => base_width * 3.0,
            HighwayType::Trunk => base_width * 2.5,
            HighwayType::Primary => base_width * 2.0,
            HighwayType::Secondary => base_width * 1.5,
            HighwayType::Tertiary => base_width * 1.2,
            HighwayType::Residential => base_width,
            HighwayType::Service => base_width * 0.8,
            HighwayType::Footway | HighwayType::Cycleway | HighwayType::Path => base_width * 0.5,
            HighwayType::Track => base_width * 0.7,
            HighwayType::Other(_) => base_width * 0.8,
        }
    }
    
    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let config: StyleConfig = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_colors() {
        let config = StyleConfig::default();
        let motorway_color = config.get_highway_color(&HighwayType::Motorway);
        
        // Should return a red-ish color for motorways
        assert!(motorway_color.r > 0.8);
    }

    #[test] 
    fn test_stroke_widths() {
        let config = StyleConfig::default();
        
        let motorway_width = config.get_stroke_width(&HighwayType::Motorway);
        let residential_width = config.get_stroke_width(&HighwayType::Residential);
        
        // Motorways should be wider than residential roads
        assert!(motorway_width > residential_width);
    }
}
