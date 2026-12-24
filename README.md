# <img width="1904" height="356" alt="banner" align="center" src="https://github.com/user-attachments/assets/da23befa-0bff-4f70-bb08-6c4a60ce3fa2" />
Schnellwerke was one of my projects that managed to evolve into something more—it was actually used by me in several other projects. Having a solid way to develop games across all platforms is great, but as a true PC gamer, I aim for much more: better graphics, higher performance, and pushing the limits of hardware.  
This is my current goal. Schnellwerke Native is a port of my graphics engine from Rust (WebAssembly) + JavaScript to Rust + C. This doesn’t mean the web version will be deprecated—on the contrary, the native and web versions will remain compatible with each other. The result will be a powerful and flexible tool that still allows for cross-platform development, while achieving significantly better performance and visuals on PC.  
# <p align="center"> Structure  </p>
Version 4.0 focuses on some major changes in engine work in the back, in this way one of the most important and notorious change is multithreading, whole rendering is now handled by a separate thread, rendering itself at this point is separated into a few threads, each of them working with data coresponding to their render pass
and the strucutre itself:  

```rust
pub struct Engine {
    pub render: Render,
    pub audio: AudioEngine,
    pub control: Control,
    pub cameras: Vec<Camera>,
    pub used_camera_count: u32,
    pub lights: Vec<Light>,
    pub used_light_count: u32,
    pub physics_tick: u32,
    pub obj_ph: Vec<PhysicsObject>,
    pub forces: Vec<Option<force::Force>>,
    pub cpu_fps: u32,
    pub gpu_fps: u32,
    pub primary_camera: usize,
    pub object_object_interaction: bool,
    pub logic_frametime: f64,
}
```

Engine handle creation and render loop handling is also quiet simple:  

```rust
let mut eng = Engine::new();

...

while eng.work(){

...

}

eng.end();
```

Here is also object structure

```rust
pub struct Object {
    pub mesh: Mesh,
    pub physic_object: PhysicsObject,
    pub is_looking_at: bool,
    pub draw: bool,
    pub draw_shadow: bool,
    pub draw_distance: f32,
    pub view_reaction_distance: f32,
    pub render_in_behind: bool,
    pub name: String,
    usage: MeshUsage,
}
```

But now creation an object is much more tricky, as it requires to load in a separate structure model, images, and shaders:  

```rust
let dvert = fs::read("shaders/vdeffered").unwrap();
let dfragem = fs::read("shaders/fdeffem").unwrap();
let shadow = fs::read("shaders/shadow").unwrap();
let mat4 = Material::new(&eng, dvert, dfragem, shadow, [engine::render::render::CullMode::CullModeBackBit, engine::render::render::CullMode::CullModeFrontBit]);
let image = Image::new_color(&eng, [i8::MAX, i8::MAX, i8::MAX, i8::MAX]);//can also be loaded from file
let mut vrt1 = ModelAsset::load_obj("assets/train_em.obj");
let md1 = Model::new(&mut eng, vrt1.vertices[0].clone());
let mut trainem = Object::new(&mut eng, md1, mat4, image, engine::render::render::MeshUsage::DefferedPass, true);

while eng.work(){
...
//but executing them is still simple
trainem.exec(&mut eng);
...
}
```

There also are some special objects, which are UItext and UIplane, that are obviosly used for ui, here an example:  

```rust
let mut viewport = UIplane::new(&mut eng, mat, image);
let mut text: [UItext; 5] = [
  UItext::new(&mut eng, matt, ti, "aAbBcCdDeEfFgGhHiIjJkKlLmMnNoOpPqQrRsStTuUvVwWxXyYzZ0123456789,.;:'+-<>_"),
  ...
];
```

they also can be intractive if you want, this will requiere to change a flag, speaking about this, here is their structure:  

```rust
pub struct UIplane{
    pub object: Object,
    pub clickzone: Clickzone,
    pub signal: bool,
    pub allow_when_mouse_locked: bool,
}

pub struct UItext{
    pub font: Image,
    pub symbols: Vec<u8>,
    pub planes: Vec<Object>,
    pub symbol_number: u32,
    pub material: Material,
    pub size: Vec2,
    pub pos: Vec3,
    pub clickzone: Clickzone,
    pub signal: bool,
    pub per_symbol: bool,
    pub allow_when_mouse_locked: bool,
    pub draw: bool,
    pub symbol_pressed: u8,
    pub symbol_index: usize,
}
```

Also, Objects can be loaded from file, via scene, in this case, engine will parse also material library, only needed thing along side textures and model itself are shaders.  
Here is scene structure:  

```rust
pub struct Scene {
    pub objects: Vec<Object>,
    pub images: Vec<Image>,
    pub models: Vec<Model>,
    pub use_global_values: bool,
    pub pos: Vec3,
    pub scale: Vec3,
    pub rot: Vec4,
    pub render_all_cameras: bool,
    pub exclude_selected_camera: bool,
    pub camera_number: i8,
    pub voxel_representation: VoxelScene,
}
```
Also it is possible now to load whole scene from a GLTF (or binary GLB) file.  
# <p align="center"> Render </p>
Rendering in Schnellwerke 4.0 Native is based on the Euclid component, which handles all interaction with the Vulkan API, as well as managing input and window operations.  
Version 4.0 includes some major changes in how engine render image, all of this to achive one very interesting goal: Software raytracing, or maybe more precise, something similar to Unreal Engine Lumen or CryEngine SVOGI, my realization being mostly similar with CryTek one, since i am using a voxel grid to make a scene aproximation, save this in a file (.pak3 extension), and later usage, shader is doing DDA inside this voxel grid, giving noisy, yet realistic lighting output with all effects that raytracing give, like indirect lighting, color bounces and other.
<img width="1920" height="1080" alt="Captură de ecran din 2026-12-24 la 15 02 02" src="https://github.com/user-attachments/assets/16f74c5f-c1d7-4136-a7e8-dcbd2fa147c9" />
In this screenshot you can clearly see how indirect lighitng works in scene with poorly iluminated regions. Shadows are still done via shadowmaps. This scene uses a voxel representation with a voxel size 0.1 units and whole voxelized scene use about ~80mb of vram (since pak3 format allows compresion, on disk it takes about ~5mb of space). 
Whole rendering proccess looks like this:  
1. Shadowmaps: Engine initially render all shadowmaps, this renderpass use only depth buffer to render.

<img width="576" height="152" alt="Captură de ecran din 2026-12-24 la 18 24 10" src="https://github.com/user-attachments/assets/74936050-ebbd-47a2-bb6e-ebecdf0e30e3" />

2. Deffered pass: Here engine render geometry, only geometry, no lighting.


<img width="768" height="146" alt="Captură de ecran din 2026-12-24 la 18 26 08" src="https://github.com/user-attachments/assets/eb2ba264-9bd9-483e-a24d-6d30e9ed3e23" />  

3. Lighting Pass: This pass is used only to compute lighting, actually one of the heaviest passes out here.  

<img width="477" height="268" alt="Captură de ecran din 2026-12-24 la 18 28 59" src="https://github.com/user-attachments/assets/74a9ccc1-0476-455f-8432-80f5499ad740" />  

4. Final pass: Here image is denoised, maybe some effects and color correction are applied and UI is rendered here.

<img width="564" height="319" alt="Captură de ecran din 2026-12-24 la 18 30 09" src="https://github.com/user-attachments/assets/a31de502-101f-43c8-ab72-8ec9a94d358e" />. 

Performance is important, so i will stop here for a bit. Overall Software RT implementation works well, but it could be better, since there is no any SVO packaging that might increase performance becuase of variable march size when doing DDA, SVO packaging is already present in code, even thou it is not implemented in shader, it was a bit harder to implement it so i decided to leave it for future. 
I tested this render on 2 different configurations: My home PC (ryzen 5 5600G, Radeon Vega 7, 16GB DDR4 3200Mhz) and Macbook Neo (A18 Pro, 8GB LPDDR5X, Render is optimized and works well via KosmicKrisp, engine can compile and work natively). Dont expect much from this hardware, Vega 7 is a iGPU that outprerforms a bit PS4 and is comparable to Steam Deck, Macbook Neo theoretically is comparable to Switch 2 in handheld mode by performance. But a combination of factors (higher raw performance, 1.8 TFlops Vega 7 VS 2.3 TFlops A18 pro, faster memory and better cache on Apple Silicon) resulted in performance being 2x-4x in same conditions on gpu side, in other words thats ~50-60 fps with 0.5 resolution scale in fullHD, and around ~30 fps with same 0.5 resolution scale and fullHD for Vega 7.  

# <p align="center"> Physics </p>
All physics calculations are not directly exposed to the programmer. They are mostly executed at the start of each new logic frame. Physics engine uses quiete simple Oriented Bounding Box (OBB) logic for collision detection, and some other easier techniques to simulate torque.  

# <p align="center"> Audio </p>
The native version of the engine uses Miniaudio for audio handling.  
It supports all popular audio formats and provides simple yet sufficient functionality—such as setting pan and volume.  
To create an audio source, the engine uses a Speaker structure, which looks like this:  

```rust
pub struct Speaker{
    pub pos: Vec3,
    pub play: bool,
    pub power: f32,
    pub use_pan: bool,
    pub pos_dependency: bool,
    pub volume: f32,
}
```

and working with this structure looks like this:  

```rust
let mut trains = Speaker::new(&mut eng, "assets/audio/train.mp3");
...
while eng.work(){
...
trains.exec(&mut eng);
...
}
```
<img width="1904" height="356" alt="Captură de ecran din 2026-12-24 la 15 02 24" src="https://github.com/user-attachments/assets/68debc18-7e8a-42fc-bf20-b9a459d661d8" />
Project Tactica! is a demo game that intends to demonstrate engine capabilities, more information here: https://github.com/VitionVlad/Project-Tactica
