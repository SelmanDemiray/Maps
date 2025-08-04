use iced::{
    widget::canvas::{self, Canvas, Event, Geometry, Path, Stroke, Frame},
    Element, Point, Rectangle,
    mouse::Cursor,
};
use core_data::prelude::*;
use super::{Message, style_config::StyleConfig};

#[derive(Debug, Clone)]
pub enum MapInteraction {
    None,
    Panning { from: Point },
}

impl Default for MapInteraction {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug)]
pub struct MapView {
    cache: canvas::Cache,
    center: Point,
    zoom: f32,
    roads: Vec<Road>,
    hovered_road: Option<i64>,
    is_dragging: bool,
    last_cursor_position: Option<Point>,
}

impl MapView {
    pub fn new() -> Self {
        Self {
            cache: canvas::Cache::default(),
            center: Point::new(0.0, 0.0), // Will be set to Kingston center
            zoom: 1.0,
            roads: Vec::new(),
            hovered_road: None,
            is_dragging: false,
            last_cursor_position: None,
        }
    }
    
    pub fn set_roads(&mut self, roads: &[Road]) {
        self.roads = roads.to_vec();
        self.cache.clear();
    }
    
    pub fn pan(&mut self, delta_x: f32, delta_y: f32) {
        self.center.x -= delta_x / self.zoom;
        self.center.y -= delta_y / self.zoom;
        self.cache.clear();
    }
    
    pub fn zoom(&mut self, delta: f32) {
        self.zoom = (self.zoom * (1.0 + delta * 0.1)).clamp(0.1, 10.0);
        self.cache.clear();
    }
    
    pub fn update_style(&mut self, _style: &StyleConfig) {
        // Style updates would trigger a redraw
        self.cache.clear();
    }
    
    pub fn view<'a>(&'a self, style: &'a StyleConfig) -> Element<'a, Message> {
        Canvas::new(MapRenderer {
            roads: &self.roads,
            center: self.center,
            zoom: self.zoom,
            style,
            hovered_road: self.hovered_road,
            cache: &self.cache,
        })
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .into()
    }
}

struct MapRenderer<'a> {
    roads: &'a [Road],
    center: Point,
    zoom: f32,
    style: &'a StyleConfig,
    hovered_road: Option<i64>,
    cache: &'a canvas::Cache,
}

impl<'a> canvas::Program<Message> for MapRenderer<'a> {
    type State = MapInteraction;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        match event {
            Event::Mouse(mouse_event) => {
                match mouse_event {
                    iced::mouse::Event::CursorMoved { .. } => {
                        if let MapInteraction::Panning { from } = *state {
                            if let Some(cursor_position) = cursor.position_in(bounds) {
                                let delta_x = cursor_position.x - from.x;
                                let delta_y = cursor_position.y - from.y;
                                *state = MapInteraction::Panning { from: cursor_position };
                                (canvas::event::Status::Captured, Some(Message::MapPanned { delta_x, delta_y }))
                            } else {
                                (canvas::event::Status::Ignored, None)
                            }
                        } else {
                            // Check for road hovering when not panning
                            if let Some(cursor_position) = cursor.position_in(bounds) {
                                let world_pos = self.screen_to_world(cursor_position, bounds);
                                let hovered_road = self.find_road_at_position(world_pos);
                                (canvas::event::Status::Captured, Some(Message::RoadHovered(hovered_road)))
                            } else {
                                (canvas::event::Status::Ignored, None)
                            }
                        }
                    }
                    iced::mouse::Event::WheelScrolled { delta } => {
                        let zoom_delta = match delta {
                            iced::mouse::ScrollDelta::Lines { y, .. } => y,
                            iced::mouse::ScrollDelta::Pixels { y, .. } => y / 100.0,
                        };
                        (canvas::event::Status::Captured, Some(Message::MapZoomed { delta: zoom_delta }))
                    }
                    iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left) => {
                        if let Some(cursor_position) = cursor.position_in(bounds) {
                            // Check for road click before starting pan
                            let world_pos = self.screen_to_world(cursor_position, bounds);
                            if let Some(road_id) = self.find_road_at_position(world_pos) {
                                (canvas::event::Status::Captured, Some(Message::RoadClicked(road_id)))
                            } else {
                                *state = MapInteraction::Panning { from: cursor_position };
                                (canvas::event::Status::Captured, None)
                            }
                        } else {
                            (canvas::event::Status::Ignored, None)
                        }
                    }
                    iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left) => {
                        *state = MapInteraction::None;
                        (canvas::event::Status::Captured, None)
                    }
                    _ => (canvas::event::Status::Ignored, None),
                }
            }
            _ => (canvas::event::Status::Ignored, None),
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: Cursor,
    ) -> Vec<Geometry> {
        let geometry = self.cache.draw(renderer, bounds.size(), |frame| {
            // Clear background
            frame.fill_rectangle(
                Point::ORIGIN,
                bounds.size(),
                iced::Color::from_rgb(0.1, 0.1, 0.15), // Dark background
            );
            
            // Draw visible roads
            for road in self.roads {
                if self.is_road_visible(road, bounds) {
                    self.draw_road(road, frame, bounds);
                }
            }
            
            // Highlight hovered road if any
            if let Some(hovered_id) = self.hovered_road {
                if let Some(road) = self.roads.iter().find(|r| r.id == hovered_id) {
                    self.draw_road_highlight(road, frame, bounds);
                }
            }
        });
        
        vec![geometry]
    }
}

impl<'a> MapRenderer<'a> {
    fn screen_to_world(&self, screen_pos: Point, bounds: Rectangle) -> Point {
        let normalized_x = (screen_pos.x - bounds.width / 2.0) / self.zoom;
        let normalized_y = (screen_pos.y - bounds.height / 2.0) / self.zoom;
        
        Point::new(
            self.center.x + normalized_x,
            self.center.y + normalized_y,
        )
    }
    
    fn world_to_screen(&self, world_pos: Point, bounds: Rectangle) -> Point {
        let screen_x = (world_pos.x - self.center.x) * self.zoom + bounds.width / 2.0;
        let screen_y = (world_pos.y - self.center.y) * self.zoom + bounds.height / 2.0;
        
        Point::new(screen_x, screen_y)
    }
    
    fn is_road_visible(&self, road: &Road, bounds: Rectangle) -> bool {
        // Simple visibility check - can be optimized with proper spatial indexing
        for coord in &road.geometry {
            let screen_pos = self.world_to_screen(
                Point::new(coord.lon as f32, -coord.lat as f32), // Flip Y for screen coordinates
                bounds
            );
            
            if screen_pos.x >= 0.0 && screen_pos.x <= bounds.width &&
               screen_pos.y >= 0.0 && screen_pos.y <= bounds.height {
                return true;
            }
        }
        false
    }
    
    fn draw_road(&self, road: &Road, frame: &mut Frame, bounds: Rectangle) {
        if road.geometry.len() < 2 {
            return;
        }
        
        let color = self.style.get_highway_color(&road.attributes.highway_type);
        let stroke_width = self.style.get_stroke_width(&road.attributes.highway_type);
        
        let path = Path::new(|builder| {
            // Convert first coordinate to screen space
            let first_coord = &road.geometry[0];
            let start_point = self.world_to_screen(
                Point::new(first_coord.lon as f32, -first_coord.lat as f32),
                bounds
            );
            builder.move_to(start_point);
            
            // Add remaining coordinates
            for coord in road.geometry.iter().skip(1) {
                let screen_point = self.world_to_screen(
                    Point::new(coord.lon as f32, -coord.lat as f32),
                    bounds
                );
                builder.line_to(screen_point);
            }
        });
        
        frame.stroke(&path, Stroke::default().with_width(stroke_width).with_color(color));
    }
    
    fn find_road_at_position(&self, world_pos: Point) -> Option<i64> {
        const HIT_TOLERANCE: f32 = 10.0; // pixels
        let tolerance_world = HIT_TOLERANCE / self.zoom;
        
        for road in self.roads {
            if road.geometry.len() < 2 {
                continue;
            }
            
            // Check if point is within road's bounding box first (quick rejection)
            let road_bbox = &road.bbox;
            let world_lat = -world_pos.y as f64; // Convert back from screen coordinates
            let world_lon = world_pos.x as f64;
            
            if world_lat < road_bbox.min_lat - tolerance_world as f64 ||
               world_lat > road_bbox.max_lat + tolerance_world as f64 ||
               world_lon < road_bbox.min_lon - tolerance_world as f64 ||
               world_lon > road_bbox.max_lon + tolerance_world as f64 {
                continue;
            }
            
            // Check distance to each line segment of the road
            for i in 0..road.geometry.len() - 1 {
                let p1 = &road.geometry[i];
                let p2 = &road.geometry[i + 1];
                
                let seg_p1 = Point::new(p1.lon as f32, -p1.lat as f32);
                let seg_p2 = Point::new(p2.lon as f32, -p2.lat as f32);
                
                let distance = point_to_line_segment_distance(world_pos, seg_p1, seg_p2);
                
                if distance <= tolerance_world {
                    return Some(road.id);
                }
            }
        }
        
        None
    }

    fn draw_road_highlight(&self, road: &Road, frame: &mut Frame, bounds: Rectangle) {
        if road.geometry.len() < 2 {
            return;
        }
        
        let stroke_width = self.style.get_stroke_width(&road.attributes.highway_type) * 1.5;
        let highlight_color = iced::Color::from_rgb(1.0, 1.0, 0.0); // Yellow highlight
        
        let path = Path::new(|builder| {
            let first_coord = &road.geometry[0];
            let start_point = self.world_to_screen(
                Point::new(first_coord.lon as f32, -first_coord.lat as f32),
                bounds
            );
            builder.move_to(start_point);
            
            for coord in road.geometry.iter().skip(1) {
                let screen_point = self.world_to_screen(
                    Point::new(coord.lon as f32, -coord.lat as f32),
                    bounds
                );
                builder.line_to(screen_point);
            }
        });
        
        frame.stroke(&path, Stroke::default().with_width(stroke_width).with_color(highlight_color));
    }
}

/// Calculate the shortest distance from a point to a line segment
fn point_to_line_segment_distance(point: Point, line_start: Point, line_end: Point) -> f32 {
    let line_vec = Point::new(line_end.x - line_start.x, line_end.y - line_start.y);
    let point_vec = Point::new(point.x - line_start.x, point.y - line_start.y);
    
    let line_length_sq = line_vec.x * line_vec.x + line_vec.y * line_vec.y;
    
    if line_length_sq == 0.0 {
        // Line segment is actually a point
        return ((point.x - line_start.x).powi(2) + (point.y - line_start.y).powi(2)).sqrt();
    }
    
    // Calculate projection parameter t
    let t = (point_vec.x * line_vec.x + point_vec.y * line_vec.y) / line_length_sq;
    let t = t.clamp(0.0, 1.0); // Clamp to line segment
    
    // Find closest point on line segment
    let closest = Point::new(
        line_start.x + t * line_vec.x,
        line_start.y + t * line_vec.y,
    );
    
    // Return distance to closest point
    ((point.x - closest.x).powi(2) + (point.y - closest.y).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point_to_line_distance() {
        let point = Point::new(1.0, 1.0);
        let line_start = Point::new(0.0, 0.0);
        let line_end = Point::new(2.0, 0.0);
        
        let distance = point_to_line_segment_distance(point, line_start, line_end);
        assert!((distance - 1.0).abs() < 0.001);
    }
    
    #[test]
    fn test_point_on_line() {
        let point = Point::new(1.0, 0.0);
        let line_start = Point::new(0.0, 0.0);
        let line_end = Point::new(2.0, 0.0);
        
        let distance = point_to_line_segment_distance(point, line_start, line_end);
        assert!(distance < 0.001);
    }
}
