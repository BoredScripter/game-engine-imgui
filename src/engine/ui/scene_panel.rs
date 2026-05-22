use crate::engine::{
    entity::{Entity, Vec2},
    scene::Scene,
};

pub fn draw(ui: &imgui::Ui, scene: &mut Scene, selected_entity: &mut Option<usize>) {
    ui.window("Scene")
        .size([300.0, 400.0], imgui::Condition::FirstUseEver)
        .build(|| {
            for (id, entity) in scene.entities_mut().enumerate() {
                let is_selected = *selected_entity == Some(id);
                let node = ui
                    .tree_node_config(format!("##{}", id))
                    .selected(is_selected)
                    .open_on_arrow(true)
                    .push();

                ui.same_line();
                if ui
                    .selectable_config(&entity.name)
                    .selected(is_selected)
                    .build()
                {
                    *selected_entity = Some(id);
                }

                if let Some(_token) = node {
                    ui.input_text("Name", &mut entity.name).build();
                    ui.input_float("X", &mut entity.position.x).build();
                    ui.input_float("Y", &mut entity.position.y).build();
                }
            }
            ui.popup("Scene Popup", || {
                if ui.menu_item("Add Entity") {
                    // Handle adding a new entity here
                    scene.add_entity(Entity::new("New Entity", Vec2 { x: 0.0, y: 0.0 }, None));
                }
            });
            if ui.is_window_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
                ui.open_popup("Scene Popup");
            }
        });
}
