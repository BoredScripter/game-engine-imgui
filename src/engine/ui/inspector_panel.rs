use crate::engine::{
    entity::{Entity, Vec2},
    scene::Scene,
};

pub fn draw(ui: &imgui::Ui, scene: &mut Scene, selected_entity: &Option<usize>) {
    ui.window("Inspector")
        .size([300.0, 400.0], imgui::Condition::FirstUseEver)
        .build(|| {
            if let Some(id) = selected_entity {
                if let Some(entity) = scene.get_entity_mut(*id) {
                    ui.input_text("Name", &mut entity.name).build();
                    ui.input_float("Position X", &mut entity.position.x).build();
                    ui.input_float("Position Y", &mut entity.position.y).build();
                }
            } else {
                ui.text("No entity selected");
            }
        });
}
