<h1 align="center">iced_m3</h1>

<div align="center">
  
  ![](https://img.shields.io/github/last-commit/ColdMaterial/iced_md3?&style=for-the-badge&color=FFFFFF&logo=git&logoColor=C9C9C9&labelColor=252525)
  ![](https://img.shields.io/github/repo-size/ColdMaterial/iced_md3?&style=for-the-badge&color=FFFFFF&logo=git&logoColor=C9C9C9&labelColor=252525)
</div>

<div align="center">
  Implementation of the <a href="https://m3.material.io">Material Design 3</a> system for the <a href="https://iced.rs/">Iced GUI library</a> 
</div>

# Features
- [Motion Physics](https://m3.material.io/styles/motion/overview)
- [Dynamic Color](https://m3.material.io/styles/color/system)
- [Elevation](https://m3.material.io/styles/elevation/overview)
- [Shapes](https://m3.material.io/styles/shape/overview-principles)
- Support for text or SVG icons

See the [website](https://coldmaterial.github.io/iced_m3) for docs and the web showcase!


# Usage
Run this in your project:
```bash
cargo add iced_m3 --git https://github.com/ColdMaterial/iced_md3.git
```

This library is constantly changing, so consider pinning a commit if you wish to use it in your
project.

Iced MD3 is compatible with Iced **`0.14.0`**, but is planned to migrate to the master branch of
Iced. Once it's fully migrated, a version compatible with the 0.14 release of iced will be published
on crates.io.

# Advanced
Additional widgets not related to the material design system. Those are gated behind the `advanced`
feature.
