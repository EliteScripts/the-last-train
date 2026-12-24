//! Sons synthétisés au démarrage : aucun fichier audio à fournir.

use crate::{partie::*, regles::Hasard, tempete::Tempete, train::Convoi};
use bevy::{audio::Volume, prelude::*};
use std::f32::consts::TAU;

const FREQ: u32 = 22_050;

#[derive(Clone, Copy, PartialEq, Debug)]
#[repr(usize)]
pub enum Son {
    Tir,
    TirLourd,
    Explosion,
    Impact,
    Blessure,
    Mort,
    Butin,
    Alerte,
    Sifflet,
    Clic,
}

/// File des sons demandés pendant l'image courante.
#[derive(Resource, Default)]
pub struct Sons(Vec<Son>);

impl Sons {
    /// Un même son n'est joué qu'une fois par image.
    pub fn jouer(&mut self, s: Son) {
        if !self.0.contains(&s) {
            self.0.push(s);
        }
    }
}

#[derive(Resource)]
pub struct Sonotheque {
    effets: Vec<Handle<AudioSource>>,
    roulement: Handle<AudioSource>,
    vent: Handle<AudioSource>,
}

#[derive(Component)]
pub enum Boucle {
    Roulement,
    Vent,
}

/// Échantillonne `f(t, bruit)` et l'emballe en WAV mono 16 bits.
fn synthese(duree: f32, mut f: impl FnMut(f32, f32) -> f32) -> AudioSource {
    let n = (duree * FREQ as f32) as u32;
    let mut o = Vec::with_capacity(44 + n as usize * 2);
    o.extend(b"RIFF");
    o.extend((36 + n * 2).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(FREQ.to_le_bytes());
    o.extend((FREQ * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend((n * 2).to_le_bytes());
    let mut graine = 0x02f6_e2b1_u32;
    for i in 0..n {
        graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let bruit = (graine >> 16) as f32 / 32_768.0 - 1.0;
        let v = f(i as f32 / FREQ as f32, bruit).clamp(-1.0, 1.0);
        o.extend(((v * 32_000.0) as i16).to_le_bytes());
    }
    AudioSource { bytes: o.into() }
}

/// Filtre passe-bas du premier ordre.
fn filtre(k: f32) -> impl FnMut(f32) -> f32 {
    let mut y = 0.0;
    move |x| {
        y += (x - y) * k;
        y
    }
}

impl FromWorld for Sonotheque {
    fn from_world(world: &mut World) -> Self {
        let mut a = world.resource_mut::<Assets<AudioSource>>();
        let sin = |f: f32, t: f32| (t * f * TAU).sin();
        let (mut f1, mut f2, mut f3, mut f4) = (filtre(0.45), filtre(0.3), filtre(0.09), filtre(0.12));
        // L'ordre suit celui de l'énumération `Son`.
        let effets = vec![
            a.add(synthese(0.13, |t, b| f1(b) * (-t * 38.0).exp() * 0.9)),
            a.add(synthese(0.4, |t, b| {
                (f2(b) * 1.3 + sin(75.0 - 60.0 * t, t) * 0.5) * (-t * 12.0).exp()
            })),
            a.add(synthese(1.1, |t, b| {
                (f3(b) * 3.2 + sin(48.0 - 18.0 * t, t) * 0.6) * (-t * 3.8).exp()
            })),
            a.add(synthese(0.1, |t, b| (sin(310.0, t) * 0.5 + b * 0.25) * (-t * 45.0).exp())),
            a.add(synthese(0.16, |t, b| (sin(190.0 - 500.0 * t, t) + b * 0.3) * (-t * 20.0).exp() * 0.7)),
            a.add(synthese(0.28, |t, b| {
                (sin(130.0 - 170.0 * t, t) * 0.6 + f4(b) * 1.4) * (-t * 11.0).exp()
            })),
            a.add(synthese(0.35, |t, _| {
                sin(if t < 0.1 { 660.0 } else { 990.0 }, t) * (-t * 8.0).exp() * 0.5
            })),
            a.add(synthese(0.9, |t, _| {
                let f = if (t * 4.0).fract() < 0.5 { 520.0 } else { 390.0 };
                sin(f, t).signum() * 0.18 * (1.0 - t / 0.9)
            })),
            a.add(synthese(1.3, |t, b| {
                let enveloppe = (t * 12.0).min(1.0) * ((1.3 - t) * 4.0).min(1.0);
                (sin(587.0, t) + sin(740.0, t) + sin(880.0, t) + b * 0.4) * 0.17 * enveloppe
            })),
            a.add(synthese(0.06, |t, _| sin(820.0, t) * (-t * 60.0).exp() * 0.5)),
        ];
        let mut g = filtre(0.07);
        // Quatre bouffées de vapeur par boucle.
        let roulement = a.add(synthese(1.2, |t, b| {
            let c = (t / 0.3).fract();
            g(b) * (3.0 * (-c * 6.0).exp() + 0.35) + sin(55.0, t) * 0.05
        }));
        let mut g = filtre(0.05);
        let vent = a.add(synthese(4.0, |t, b| g(b) * (2.2 + sin(0.5, t) + 0.5 * sin(1.25, t))));
        Self { effets, roulement, vent }
    }
}

pub fn installer_boucles(mut commands: Commands, s: Res<Sonotheque>) {
    let reglage = PlaybackSettings { volume: Volume::Linear(0.0), ..PlaybackSettings::LOOP };
    commands.spawn((Boucle::Roulement, AudioPlayer(s.roulement.clone()), reglage));
    commands.spawn((Boucle::Vent, AudioPlayer(s.vent.clone()), reglage));
}

pub fn emettre(mut commands: Commands, mut sons: ResMut<Sons>, s: Res<Sonotheque>, mut h: ResMut<Hasard>) {
    for son in sons.0.drain(..) {
        let volume = match son {
            Son::Tir => 0.22,
            Son::TirLourd => 0.38,
            Son::Explosion => 0.7,
            Son::Impact | Son::Clic => 0.25,
            _ => 0.4,
        };
        commands.spawn((
            AudioPlayer(s.effets[son as usize].clone()),
            PlaybackSettings {
                volume: Volume::Linear(volume),
                speed: h.entre(0.92, 1.08),
                ..PlaybackSettings::DESPAWN
            },
        ));
    }
}

pub fn regler_boucles(
    convoi: Res<Convoi>,
    pause: Res<Time<Virtual>>,
    tempete: Res<Tempete>,
    ecran: Res<State<Ecran>>,
    mut q: Query<(&Boucle, &mut AudioSink)>,
) {
    let marche = *ecran.get() != Ecran::Fin && !pause.is_paused();
    for (b, mut sink) in &mut q {
        let volume = match b {
            _ if !marche => 0.0,
            Boucle::Roulement => (convoi.vitesse / 20.0).min(1.0) * 0.45,
            Boucle::Vent => 0.05 + tempete.intensite * 0.75,
        };
        sink.set_volume(Volume::Linear(volume));
        if let Boucle::Roulement = b {
            sink.set_speed((convoi.vitesse / 13.0).clamp(0.4, 1.6));
        }
    }
}
