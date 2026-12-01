half_of_cores() {
  if command -v nproc >/dev/null 2>&1; then
    cores=$(nproc)
  else
    cores=$(sysctl -n hw.ncpu)
  fi
  half=$((cores / 2))
  if [ "$half" -lt 1 ]; then
    half=1
  fi
  echo "$half"
}
