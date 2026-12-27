# Sabiyomi

## Infrastructure

```text
sabiyomi/
├── Cargo.toml                 # Workspace definition & shared dependencies
├── README.md
├── .gitignore
├── crates/
│   ├── sabiyomi-core/         # Backend library (no UI dependencies)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs         # Public API exported to the UI
│   │       ├── models/        # Manga, Chapter, Page, Source structs
│   │       ├── db/            # SQLite connection, migrations & queries
│   │       ├── extensions/    # rquickjs runtime, bridge functions & loader
│   │       ├── scrapers/      # Native Rust scrapers (e.g., MangaDex)
│   │       └── download/      # Async download queue & XDG disk cache
│   │
│   └── sabiyomi-ui/           # Iced Wayland application (binary)
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs        # Window setup, Wayland/wgpu config & event loop
│           ├── app.rs         # Root Elm state (Model, Message, update, view)
│           ├── theme.rs       # Custom dark/light Iced styles & colors
│           ├── views/         # Full screens (library, browse, details, reader)
│           └── widgets/       # Reusable UI components (manga_card, nav_bar)
└── assets/                    # App icons, bundled fonts & placeholder covers
