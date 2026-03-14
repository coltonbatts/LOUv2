# LOUv2: AI-Powered Operator Workspaces

LOUv2 is a modern, high-performance desktop application built with **Tauri**, **React**, and **Rust**. It provides a sophisticated environment for managing trusted workspaces and interacting with local AI models (like LiquidAI and Llama.cpp) through a feature-rich "Operator" interface.

## Key Features

- **Project-Centric Workspaces**: Add and manage trusted folders as persistent workspaces.
- **Deep Context Acquisition**:
  - **Automated Scanning**: Quickly indexes your workspace to build a comprehensive context snapshot.
  - **Smart Search**: Retrieve relevant code snippets and files with semantic-aware search.
  - **Context Pining**: Selective "pinning" of search results and file previews to curate the perfect context packet for LLM prompts.
- **Operator Run Panel**:
  - **Multi-Mode Interaction**: Switch between question answering, code generation, and custom operator modes.
  - **Local Model Presets**: Built-in support for LiquidAI (LFM-2.5-1.2B) and Llama.cpp with optimized settings.
  - **Real-time Context Tray**: Monitor exactly what information is being sent to your model.
- **Privacy First**: Designed for local-first operations, keeping your data and source code on your machine.

## Tech Stack

- **Frontend**: React 19, Vite, TypeScript
- **Backend**: Rust (via Tauri 2.0)
- **Database**: SQLite (managed via Rust/Rusqlite)
- **Styling**: Vanilla CSS with a focus on modern, premium aesthetics

## Getting Started

### Prerequisites

- [Node.js](https://nodejs.org/) (v20+)
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/prerequisites)

### Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/coltonbatts/LOUv2.git
   cd LOUv2
   ```

2. Install dependencies:
   ```bash
   npm install
   ```

3. Run the application in development mode:
   ```bash
   npm run tauri dev
   ```

## Development

- `npm run dev`: Starts the Vite development server for the frontend.
- `npm run build`: Builds the production-ready frontend and backend.
- `src-tauri/`: Contains the Rust backend logic, including workspace scanning and model orchestration.
- `src/`: Contains the React frontend components and state management.

## License

[Add License Information Here]
