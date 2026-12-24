//! Claude Desktop Buddy, plattformunabhängiger Teil: Figuren laden, Posen malen (später: Verhalten, Partikel …).
//! Läuft und testet auch unter Linux. Die Figuren-Daten kommen aus `archiv/electron/tools/export-sprites.js`.

#![allow(clippy::collapsible_if)]

pub mod canvas;
pub mod claude;
pub mod kalender;
pub mod pet;
pub mod pfad;
pub mod scene;
pub mod screen;
pub mod settings;
pub mod sha256;
pub mod sprites;
pub mod stats;
pub mod symbol;
pub mod uebersicht;
pub mod umstieg;
pub mod update;
pub mod wetter;
