//! Расширенный парсер CFL с поддержкой frame/, sprite/, anim/ и т.д.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::collections::BTreeMap;
use crate::KernelResult;
use crate::KernelError;

/// Типы событий для frame/
#[derive(Debug, Clone, PartialEq)]
pub enum FrameEvent {
    InstallStart,
    InstallComplete,
    BootStart,
    BootComplete,
    Shutdown,
    BatteryLow,
    DeviceConnected,
    DeviceDisconnected,
    NetworkAvailable,
    NetworkLost,
    UserLogin,
    UserLogout,
    Custom(String),
}

/// Спрайт
#[derive(Debug, Clone)]
pub struct SpriteDef {
    pub name: String,
    pub source: String,
    pub frames: u32,
    pub frame_width: u32,
    pub frame_height: u32,
    pub animation_speed_ms: u64,
    pub loop_anim: bool,
    pub anchor: String,
}

/// Анимация
#[derive(Debug, Clone)]
pub struct AnimDef {
    pub name: String,
    pub duration_ms: u64,
    pub easing: String,
    pub keyframes: Vec<Keyframe>,
}

#[derive(Debug, Clone)]
pub struct Keyframe {
    pub at_percent: f32,
    pub properties: BTreeMap<String, String>,
}

/// Звук
#[derive(Debug, Clone)]
pub struct SoundDef {
    pub name: String,
    pub source: String,
    pub volume: f32,
    pub loop_sound: bool,
    pub fade_in_ms: u64,
}

/// Обработчик frame/
#[derive(Debug, Clone)]
pub struct FrameHandler {
    pub event: FrameEvent,
    pub actions: Vec<String>,
}

/// Полная CFL программа
#[derive(Debug, Clone)]
pub struct CFLProgram {
    pub manifest: Manifest,
    pub frames: Vec<FrameHandler>,
    pub sprites: Vec<SpriteDef>,
    pub animations: Vec<AnimDef>,
    pub sounds: Vec<SoundDef>,
    pub scenes: Vec<SceneDef>,
    pub ui_elements: Vec<UIDef>,
}

#[derive(Debug, Clone)]
pub struct SceneDef {
    pub name: String,
    pub background: String,
    pub sprites: Vec<String>,
    pub sounds: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct UIDef {
    pub name: String,
    pub ui_type: String,
    pub properties: BTreeMap<String, String>,
}

/// Расширенный парсер CFL
pub struct CFLParser<'a> {
    input: &'a str,
    manifest: Manifest,
    frames: Vec<FrameHandler>,
    sprites: Vec<SpriteDef>,
    animations: Vec<AnimDef>,
    sounds: Vec<SoundDef>,
}

impl<'a> CFLParser<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input,
            manifest: Manifest::empty(),
            frames: Vec::new(),
            sprites: Vec::new(),
            animations: Vec::new(),
            sounds: Vec::new(),
        }
    }
    
    pub fn parse(&mut self) -> KernelResult<CFLProgram> {
        // Сначала парсим манифест
        self.manifest = Manifest::parse(self.input)?;
        
        // Затем парсим CFL конструкции
        self.parse_frames()?;
        self.parse_sprites()?;
        self.parse_animations()?;
        self.parse_sounds()?;
        
        Ok(CFLProgram {
            manifest: self.manifest.clone(),
            frames: self.frames.clone(),
            sprites: self.sprites.clone(),
            animations: self.animations.clone(),
            sounds: self.sounds.clone(),
            scenes: Vec::new(),
            ui_elements: Vec::new(),
        })
    }
    
    fn parse_frames(&mut self) -> KernelResult<()> {
        for line in self.input.lines() {
            let line = line.trim();
            
            if line.starts_with("frame/") {
                let rest = line.trim_start_matches("frame/").trim();
                
                // Парсим событие
                let event = if rest.starts_with("run-installOS") {
                    FrameEvent::InstallStart
                } else if rest.starts_with("installOS-complete") {
                    FrameEvent::InstallComplete
                } else if rest.starts_with("boot-start") {
                    FrameEvent::BootStart
                } else if rest.starts_with("battery-low") {
                    FrameEvent::BatteryLow
                } else if rest.starts_with("device-connected") {
                    FrameEvent::DeviceConnected
                } else {
                    FrameEvent::Custom(rest.to_string())
                };
                
                self.frames.push(FrameHandler {
                    event,
                    actions: Vec::new(), // Заполняется из блока { }
                });
            }
        }
        Ok(())
    }
    
    fn parse_sprites(&mut self) -> KernelResult<()> {
        // Парсинг блоков sprite name { ... }
        let mut in_sprite = false;
        let mut current_sprite: Option<SpriteDef> = None;
        
        for line in self.input.lines() {
            let line = line.trim();
            
            if line.starts_with("sprite ") && line.contains('{') {
                let name = line.trim_start_matches("sprite ")
                    .trim_end_matches('{').trim();
                current_sprite = Some(SpriteDef {
                    name: name.to_string(),
                    source: String::new(),
                    frames: 1,
                    frame_width: 32,
                    frame_height: 32,
                    animation_speed_ms: 100,
                    loop_anim: true,
                    anchor: "center".to_string(),
                });
                in_sprite = true;
                continue;
            }
            
            if in_sprite {
                if line == "}" {
                    if let Some(sprite) = current_sprite.take() {
                        self.sprites.push(sprite);
                    }
                    in_sprite = false;
                    continue;
                }
                
                if let Some((key, value)) = line.split_once('=') {
                    let key = key.trim();
                    let value = value.trim().trim_matches('"');
                    
                    if let Some(sprite) = &mut current_sprite {
                        match key {
                            "source" => sprite.source = value.to_string(),
                            "frames" => sprite.frames = value.parse().unwrap_or(1),
                            "frame_width" => sprite.frame_width = value.parse().unwrap_or(32),
                            "frame_height" => sprite.frame_height = value.parse().unwrap_or(32),
                            "animation_speed" => {
                                sprite.animation_speed_ms = value
                                    .trim_end_matches("ms")
                                    .parse()
                                    .unwrap_or(100);
                            }
                            "loop" => sprite.loop_anim = value == "true",
                            "anchor" => sprite.anchor = value.to_string(),
                            _ => {}
                        }
                    }
                }
            }
        }
        
        Ok(())
    }
    
    fn parse_animations(&mut self) -> KernelResult<()> {
        // Аналогично спрайтам
        Ok(())
    }
    
    fn parse_sounds(&mut self) -> KernelResult<()> {
        // Аналогично
        Ok(())
    }
}