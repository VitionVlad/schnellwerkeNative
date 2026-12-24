use crate::{engine::math::{vec3::Vec3}, game::GameSession};

pub fn pivot_animation(session: &mut GameSession){
    session.scn.objects[session.pivot.id].mesh.ubo[55] = 12.0;
    let speedx = session.scn.objects[session.pivot.id].physic_object.speed.x;
    let speedz = session.scn.objects[session.pivot.id].physic_object.speed.z;
    if speedx > 0.1{
        session.scn.objects[session.pivot.id].physic_object.rot = Vec3{x: 1.5708, y: 0.0, z: 0.0}.to_quat();
    }else if speedx < -0.1{
        session.scn.objects[session.pivot.id].physic_object.rot = Vec3{x: 1.5708, y: 3.14159, z: 0.0}.to_quat();
    }
    if speedx.abs().max(speedz.abs()) > 0.5 {
        session.scn.objects[session.pivot.id].mesh.ubo[54] = session.current_anim_frame as f32 + 6.0;
    }else{
        session.scn.objects[session.pivot.id].mesh.ubo[54] = session.current_anim_frame as f32;
    }

    for enemy in &session.enemies {
        session.scn.objects[enemy.id].mesh.ubo[55] = 7.0;
        let speedx = session.scn.objects[enemy.id].physic_object.speed.x;
        let speedz = session.scn.objects[enemy.id].physic_object.speed.z;
        if speedx.abs().max(speedz.abs()) > 0.5 {
            session.scn.objects[enemy.id].mesh.ubo[54] = session.current_anim_frame as f32 + 1.0;
        }else{
            session.scn.objects[enemy.id].mesh.ubo[54] = 0.0;
        }
    }
}

pub fn anim_work(session: &mut GameSession){
    pivot_animation(session);
    session.anim_counter += 1;
    if session.anim_counter >= (session.eng.cpu_fps / 3) as usize {
        session.anim_counter = 0;
        session.current_anim_frame += 1;
        if session.current_anim_frame == 6 {
            session.current_anim_frame = 0;
        }
    }
}