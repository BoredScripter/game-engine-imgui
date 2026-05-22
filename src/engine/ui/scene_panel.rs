use crate::engine::{
    entity::{Entity, Vec2},
    scene::Scene,
};

pub fn draw(ui: &imgui::Ui, scene: &mut Scene, selected_entity: &mut Option<usize>) {
    // Tracks which entity (if any) was right-clicked this frame, so the popup
    // can use it as the parent when spawning a child entity.
    let mut right_clicked_entity: Option<usize> = None;

    ui.window("Scene")
        .size([300.0, 400.0], imgui::Condition::FirstUseEver)
        .build(|| {
            for (id, entity) in scene.entities().enumerate() {
                let state = ui
                    .tree_node_config(format!("##{}", id))
                    .open_on_arrow(true)
                    .push();

                ui.same_line();
                if ui
                    .selectable_config(format!("{}##{}", entity.name, id))
                    .selected(selected_entity == &Some(id))
                    .build()
                {
                    *selected_entity = Some(id);
                }

                // Right-click on this selectable: select it and mark it as the
                // context-menu target so "Add Entity" creates a child of it.
                if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
                    *selected_entity = Some(id);
                    right_clicked_entity = Some(id);
                    ui.open_popup("Scene Popup");
                }

                if let Some(_) = state {
                    ui.indent();
                    ui.text("Some children here later");
                    ui.unindent();
                }
            }

            // Right-click on blank window space: open popup with no parent target.
            if ui.is_window_hovered()
                && !ui.is_any_item_hovered()
                && ui.is_mouse_clicked(imgui::MouseButton::Right)
            {
                ui.open_popup("Scene Popup");
            }

            let parent_for_popup = right_clicked_entity;
            ui.popup("Scene Popup", || {
                if ui.menu_item("Add Entity") {
                    scene.add_entity(Entity::new(
                        "New Entity",
                        Vec2 { x: 0.0, y: 0.0 },
                        parent_for_popup,
                    ));
                }
            });
        });
}
