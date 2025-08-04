use iced::{
    widget::{column, text, button, container, scrollable},
    Element, Length, Alignment,
};
use core_data::prelude::*;
use super::{Message, style_config::StyleConfig};

#[derive(Debug)]
pub struct SidePanel {
    // Panel state
}

impl SidePanel {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn view(&self, selected_road: &Option<Road>, _style: &StyleConfig) -> Element<Message> {
        let mut content = column![
            text("Kingston Street Visualizer")
                .size(24)
                .style(iced::theme::Text::Color(iced::Color::WHITE)),
            
            text("Controls")
                .size(18)
                .style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.8, 0.8))),
                
            button("Load Data")
                .on_press(Message::LoadData)
                .style(iced::theme::Button::Primary),
                
            button("Check Updates")
                .on_press(Message::CheckForUpdates)
                .style(iced::theme::Button::Secondary),
                
            button("Toggle Theme")
                .on_press(Message::ToggleTheme)
                .style(iced::theme::Button::Secondary),
        ]
        .spacing(10)
        .align_items(Alignment::Start);
        
        // Add road details if one is selected
        if let Some(road) = selected_road {
            content = content.push(
                column![
                    text("Selected Road")
                        .size(18)
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.8, 0.8))),
                    
                    text(format!("ID: {}", road.id)),
                    
                    text(format!("Name: {}", 
                        road.attributes.name.as_deref().unwrap_or("Unnamed"))),
                    
                    text(format!("Type: {:?}", road.attributes.highway_type)),
                    
                    text(format!("Lanes: {}", 
                        road.attributes.lanes.map_or("Unknown".to_string(), |l| l.to_string()))),
                    
                    text(format!("Max Speed: {}", 
                        road.attributes.maxspeed.map_or("Unknown".to_string(), |s| format!("{} km/h", s)))),
                    
                    text(format!("Surface: {}", 
                        road.attributes.surface.as_deref().unwrap_or("Unknown"))),
                    
                    text(format!("One Way: {}", road.attributes.oneway)),
                    
                    text(format!("Bridge: {}", road.attributes.bridge)),
                    
                    text(format!("Tunnel: {}", road.attributes.tunnel)),
                ]
                .spacing(5)
            );
        } else {
            content = content.push(
                column![
                    text("No Road Selected")
                        .size(20)
                        .style(iced::theme::Text::Color(iced::Color::from_rgb(0.8, 0.8, 0.8))),
                    
                    text("Click on a road to view details"),
                ]
                .spacing(10)
            );
        }
        
        container(
            scrollable(content)
                .width(Length::Fill)
                .height(Length::Fill)
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(20)
        .style(iced::theme::Container::Box)
        .into()
    }
}
