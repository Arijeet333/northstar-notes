\# ✨ Northstar Notes



<p align="center">

&#x20; <strong>A lightweight, modern note-taking application powered by Rust and WebAssembly.</strong>

</p>



<p align="center">

&#x20; <a href="https://Arijeet333.github.io/northstar-notes/">

&#x20;   <strong>🌐 Visit Northstar Notes →</strong>

&#x20; </a>

</p>



<p align="center">

&#x20; <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge\&logo=rust\&logoColor=white" />

&#x20; <img src="https://img.shields.io/badge/Leptos-7C3AED?style=for-the-badge" />

&#x20; <img src="https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge\&logo=webassembly\&logoColor=white" />

&#x20; <img src="https://img.shields.io/badge/GitHub%20Pages-222222?style=for-the-badge\&logo=githubpages\&logoColor=white" />

</p>



\---



\## 🚀 Overview



\*\*Northstar Notes\*\* is a browser-based note-taking application built with Rust, Leptos, and WebAssembly.



The project explores the capabilities of Rust in frontend application development, combining WebAssembly compilation with Leptos' reactive programming model to deliver a lightweight browser experience.



\## ✨ Features



\- 📝 Create and manage notes.

\- ⚡ WebAssembly-powered application.

\- 🦀 Built using Rust and Leptos.

\- 💾 Browser-based storage using Gloo Storage.

\- 🎯 Lightweight client-side architecture.

\- 🌐 Hosted on GitHub Pages.

\- 🔄 Automated deployment through GitHub Actions.



\## 🛠️ Technology Stack



| Technology | Purpose |

|---|---|

| Rust | Core programming language |

| Leptos 0.7 | Reactive UI framework |

| WebAssembly | Browser execution target |

| Gloo Storage | Browser storage |

| wasm-bindgen | Rust and JavaScript interoperability |

| Trunk | WebAssembly build tool |

| GitHub Actions | CI/CD automation |

| GitHub Pages | Application hosting |



\## 🏗️ Project Structure



```text

rustnote/

│

├── apps/

│   └── leptos-notes/

│       ├── src/

│       ├── index.html

│       ├── Cargo.toml

│       └── Trunk.toml

│

├── crates/

│   └── note-core/

│

├── .github/

│   └── workflows/

│       └── deploy.yml

│

├── Cargo.toml

└── README.md

```



\## 💻 Run Locally



\### Prerequisites



\- Rust

\- Cargo

\- WebAssembly compilation target

\- Trunk



\### 1. Clone the repository



```bash

git clone https://github.com/Arijeet333/northstar-notes.git

```



\### 2. Navigate into the project



```bash

cd northstar-notes

```



\### 3. Install the WebAssembly target



```bash

rustup target add wasm32-unknown-unknown

```



\### 4. Install Trunk



```bash

cargo install trunk --locked

```



\### 5. Run the application



```bash

cd apps/leptos-notes

trunk serve

```



Open the local URL displayed in your terminal.



\## 📦 Production Build



From the `apps/leptos-notes` directory:



```bash

trunk build --release

```



The optimized production build will be generated inside:



```text

apps/leptos-notes/dist/

```



\## 🌍 Deployment



Northstar Notes is deployed using \*\*GitHub Pages\*\*.



The project uses GitHub Actions to automate the deployment process whenever new changes are pushed to the `main` branch.



\*\*Live application:\*\*



https://Arijeet333.github.io/northstar-notes/



\## 🔄 Continuous Integration \& Deployment



Deployment workflow:



1\. Changes are pushed to `main`.

2\. GitHub Actions checks out the repository.

3\. Rust and the WebAssembly target are installed.

4\. Trunk builds the application in release mode.

5\. The generated `dist` directory is uploaded.

6\. GitHub Pages publishes the application.



\## 🗺️ Roadmap



\- \[x] Rust + Leptos project setup

\- \[x] WebAssembly compilation

\- \[x] GitHub repository setup

\- \[x] Automated GitHub Pages deployment

\- \[ ] Further UI and usability improvements

\- \[ ] Additional note-management capabilities



\## 🤝 Contributing



Contributions, suggestions, and bug reports are welcome.



1\. Fork the repository.

2\. Create a feature branch.

3\. Commit your changes.

4\. Open a pull request.



\## 📄 License



This project is currently distributed without a specified open-source license. Licensing information will be added separately.



\---



<p align="center">

&#x20; <strong>Built with 🦀 Rust, powered by WebAssembly.</strong>

</p>



<p align="center">

&#x20; <a href="https://github.com/Arijeet333/northstar-notes">GitHub Repository</a>

&#x20; ·

&#x20; <a href="https://Arijeet333.github.io/northstar-notes/">Live Application</a>

</p>

