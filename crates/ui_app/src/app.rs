use iced::{
    Application, Command, Element, Subscription,
    theme::Theme, executor,
};
use core_data::prelude::*;
use log::{info, error};

mod map_view;
mod side_panel;
mod style_config;

use map_view::MapView;
use side_panel::SidePanel;
use style_config::StyleConfig;

#[derive(Debug)]
pub struct StreetVisualizerApp {
    map_view: MapView,
    side_panel: SidePanel,
    style_config: StyleConfig,
    roads: Vec<Road>,
    selected_road: Option<Road>,
    theme: Theme,
}

#[derive(Debug, Clone)]
pub enum Message {
    // Map interactions
    MapPanned { delta_x: f32, delta_y: f32 },
    MapZoomed { delta: f32 },
    RoadHovered(Option<i64>),
    RoadClicked(i64),
    
    // Data operations
    LoadData,
    DataLoaded(Result<Vec<Road>>),
    
    // UI interactions
    ToggleTheme,
    StyleConfigChanged(StyleConfig),
    
    // Updates
    CheckForUpdates,
    UpdatesApplied(Result<()>),
}

impl Application for StreetVisualizerApp {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        let app = Self {
            map_view: MapView::new(),
            side_panel: SidePanel::new(),
            style_config: StyleConfig::default(),
            roads: Vec::new(),
            selected_road: None,
            theme: Theme::Dark,
        };

        let load_command = Command::perform(load_initial_data(), Message::DataLoaded);
        
        (app, load_command)
    }

    fn title(&self) -> String {
        "Kingston Street Visualizer".to_string()
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::MapPanned { delta_x, delta_y } => {
                self.map_view.pan(delta_x, delta_y);
                Command::none()
            }
            
            Message::MapZoomed { delta } => {
                self.map_view.zoom(delta);
                Command::none()
            }
            
            Message::RoadHovered(road_id) => {
                // Update hover state
                if let Some(id) = road_id {
                    // Find and highlight the road
                    info!("Hovering over road: {}", id);
                }
                Command::none()
            }
            
            Message::RoadClicked(road_id) => {
                // Select the road for detailed view
                self.selected_road = self.roads.iter()
                    .find(|r| r.id == road_id)
                    .cloned();
                Command::none()
            }
            
            Message::LoadData => {
                Command::perform(load_initial_data(), Message::DataLoaded)
            }
            
            Message::DataLoaded(result) => {
                match result {
                    Ok(roads) => {
                        info!("Loaded {} roads", roads.len());
                        self.roads = roads;
                        self.map_view.set_roads(&self.roads);
                    }
                    Err(e) => {
                        error!("Failed to load data: {}", e);
                    }
                }
                Command::none()
            }
            
            Message::ToggleTheme => {
                self.theme = match self.theme {
                    Theme::Light => Theme::Dark,
                    Theme::Dark => Theme::Light,
                    _ => Theme::Dark, // Default fallback
                };
                Command::none()
            }
            
            Message::StyleConfigChanged(config) => {
                self.style_config = config;
                self.map_view.update_style(&self.style_config);
                Command::none()
            }
            
            Message::CheckForUpdates => {
                Command::perform(check_for_updates(), Message::UpdatesApplied)
            }
            
            Message::UpdatesApplied(result) => {
                match result {
                    Ok(_) => {
                        info!("Updates applied successfully");
                        // Reload data after updates
                        Command::perform(load_initial_data(), Message::DataLoaded)
                    }
                    Err(e) => {
                        error!("Failed to apply updates: {}", e);
                        Command::none()
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<Self::Message> {
        let map_content = self.map_view.view(&self.style_config);
        let side_content = self.side_panel.view(&self.selected_road, &self.style_config);
        
        iced::widget::row![
            iced::widget::container(map_content).width(iced::Length::FillPortion(3)),
            iced::widget::container(side_content).width(iced::Length::FillPortion(1))
        ]
        .into()
    }

    fn theme(&self) -> Self::Theme {
        self.theme.clone()
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        // Set up periodic update checks
        iced::time::every(std::time::Duration::from_secs(3600))
            .map(|_| Message::CheckForUpdates)
    }
}

async fn load_initial_data() -> Result<Vec<Road>> {
    // Placeholder - will load from actual database
    info!("Loading initial road data...");
    
    // For now, return mock data
    let mock_road = Road::new(
        1,
        vec![
            Coordinate::new(44.2, -76.5)?,
            Coordinate::new(44.21, -76.51)?,
        ],
        RoadAttributes {
            name: Some("King Street".to_string()),
            highway_type: HighwayType::Primary,
            lanes: Some(4),
            maxspeed: Some(50),
            ..Default::default()
        }
    );
    
    Ok(vec![mock_road])
}

async fn check_for_updates() -> Result<()> {
    info!("Checking for OSM data updates...");
    // Placeholder - will integrate with osm_import crate
    Ok(())
}
