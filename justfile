mod etl
mod warehouse
mod analytics
mod paper
mod references
mod skills '.agents/skills/justfile'

default:
  @just --list --list-submodules

# Launch Zellij development layout
enter:
  zellij --layout .ide/dev.kdl

# Build all container images required by the project
build-containers:
  just etl build-compiler
  just etl build
  just analytics build-container
  just paper build-container

# Full project setup: build images, install BI & agent dependencies, clone references, and download data
setup: build-containers
  just analytics setup
  just skills install
  just references clone
  just etl download
