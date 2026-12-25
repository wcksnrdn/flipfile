// Translate (Office > PDF Tools): a PDF in another language with its layout kept, written
// by a translation model running on this computer.
//
// - models:   the two models, downloaded in the Ring Workshop when someone wants them
// - document: a PDF translated and put together again
// - read:     a page's characters, lines and pieces of lines
// - content:  cutting text out of a page's instructions
// - layout:   paragraphs, their room on the page, and text fitted into it
// - server:   the engine that runs them (llama.cpp), started for a translation
// - translator: a document's paragraphs turned into another language
// - tags:     the marks they carry their styles and formulas with
// - languages: what can be translated into, and what a document is written in
// - download: one large file, picked up where it stopped and checked before it is used

mod content;
pub mod document;
mod download;
pub mod languages;
mod layout;
pub mod models;
mod read;
pub mod server;
mod tags;
pub mod translator;
