#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LABEL="rsx.managed=true"
CONTAINER="rsx-sandbox"
SANDBOX_IMAGE="rsx-sandbox"
RUST_IMAGE="rsx-rust:1.100.0"
NETWORK="rsx-net"
VOLUME="rsx-cargo-cache"

exists_container() { docker container inspect "$CONTAINER" >/dev/null 2>&1; }
running() { [ "$(docker container inspect -f '{{.State.Running}}' "$CONTAINER" 2>/dev/null)" = "true" ]; }
need_running() { running || { echo "The sandbox is not running. Start it with: ./rsx start" >&2; exit 1; }; }

usage() {
  cat <<'EOF'
Usage: ./rsx <command>

  start            build (first time) and start the sandbox
  shell            open a bash shell inside the sandbox
  run <id> [-- args]  copy example <id> to /work/<id> and run it
  status           say whether the sandbox is running
  stop             stop the sandbox, keeping everything inside
  remove           delete the sandbox container, network, volume and images
EOF
}

build_images() {
  if ! docker image inspect "$RUST_IMAGE" >/dev/null 2>&1; then
    docker build -t "$RUST_IMAGE" -f "$ROOT/docker/rust.Dockerfile" "$ROOT/docker"
  fi
  if ! docker image inspect "$SANDBOX_IMAGE" >/dev/null 2>&1; then
    docker build -t "$SANDBOX_IMAGE" -f "$ROOT/docker/sandbox.Dockerfile" "$ROOT/docker"
  fi
}

cmd_start() {
  if running; then echo "The sandbox is already running."; return; fi
  build_images
  docker network inspect "$NETWORK" >/dev/null 2>&1 || docker network create --label "$LABEL" "$NETWORK" >/dev/null
  docker volume inspect "$VOLUME" >/dev/null 2>&1 || docker volume create --label "$LABEL" "$VOLUME" >/dev/null
  if exists_container; then
    docker start "$CONTAINER" >/dev/null
  else
    docker run -d --name "$CONTAINER" --label "$LABEL" --network "$NETWORK" \
      -v "$VOLUME:/cache" \
      -v "$ROOT/examples:/course/examples:ro" \
      -p 127.0.0.1:4650-4659:4650-4659 \
      "$SANDBOX_IMAGE" >/dev/null
    docker exec "$CONTAINER" sh -c 'mkdir -p /cache/registry && rm -rf /usr/local/cargo/registry && ln -s /cache/registry /usr/local/cargo/registry'
  fi
  echo "The sandbox is running. Open a shell with: ./rsx shell"
}

cmd_shell() {
  need_running
  docker exec -it -w /work "$CONTAINER" bash
}

cmd_run() {
  local id="${1:-}"
  [ -n "$id" ] || { echo "Usage: ./rsx run <id> [-- args]" >&2; exit 2; }
  shift
  [ "${1:-}" = "--" ] && shift
  [[ "$id" =~ ^[a-z0-9_-]+$ ]] || { echo "Not an example id: $id" >&2; exit 2; }
  [ -d "$ROOT/examples/sandbox/$id" ] || { echo "No sandbox example called $id (see examples/sandbox/)." >&2; exit 2; }
  need_running
  if ! docker exec "$CONTAINER" test -d "/work/$id"; then
    docker exec "$CONTAINER" cp -r "/course/examples/sandbox/$id" "/work/$id"
    echo "Copied the example to /work/$id. Edit it there with ./rsx shell."
  fi
  local tty=()
  [ -t 0 ] && [ -t 1 ] && tty=(-it)
  docker exec ${tty[@]+"${tty[@]}"} -w "/work/$id" "$CONTAINER" cargo run -q -- "$@"
}

cmd_status() {
  if running; then echo "running"
  elif exists_container; then echo "stopped"
  else echo "not created"; fi
}

cmd_stop() {
  if running; then docker stop "$CONTAINER" >/dev/null; echo "Stopped. Everything inside is kept."
  else echo "The sandbox is not running."; fi
}

cmd_remove() {
  local removed=0
  if exists_container; then docker rm -f "$CONTAINER" >/dev/null; removed=1; fi
  if docker network inspect "$NETWORK" >/dev/null 2>&1; then docker network rm "$NETWORK" >/dev/null; removed=1; fi
  if docker volume inspect "$VOLUME" >/dev/null 2>&1; then docker volume rm "$VOLUME" >/dev/null; removed=1; fi
  for image in "$SANDBOX_IMAGE" "$RUST_IMAGE"; do
    if docker image inspect "$image" >/dev/null 2>&1; then docker image rm "$image" >/dev/null; removed=1; fi
  done
  if [ "$removed" = 1 ]; then echo "Removed the sandbox. The base image rust:1.100.0 is left in place."
  else echo "Nothing to remove."; fi
}

case "${1:-}" in
  start) cmd_start ;;
  shell) cmd_shell ;;
  run) shift; cmd_run "$@" ;;
  status) cmd_status ;;
  stop) cmd_stop ;;
  remove) cmd_remove ;;
  -h|--help|help) usage ;;
  *) usage >&2; exit 2 ;;
esac
