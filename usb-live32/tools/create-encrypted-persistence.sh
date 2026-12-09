#!/usr/bin/env bash
set -Eeuo pipefail

usage() {
  echo "Usage: sudo $0 /dev/PARTITION"
  echo "Example: sudo $0 /dev/sdX2"
  echo "The selected partition will be erased. Do not pass the whole USB disk."
}

if [[ ${EUID} -ne 0 ]]; then
  echo "Run this helper with sudo." >&2
  exit 1
fi
if [[ $# -ne 1 ]]; then usage; exit 2; fi

device="$1"
if [[ ! -b "$device" ]]; then
  echo "Not a block device: $device" >&2
  exit 2
fi
if [[ "$(lsblk -dn -o TYPE "$device")" != "part" ]]; then
  echo "Refusing to format a whole disk. Pass one dedicated partition." >&2
  exit 2
fi
if lsblk -nr -o MOUNTPOINT "$device" | grep -q '[^[:space:]]'; then
  echo "The selected partition (or one of its children) is mounted. Unmount it first." >&2
  exit 2
fi
if ! command -v cryptsetup >/dev/null || ! command -v mkfs.ext4 >/dev/null; then
  echo "Install cryptsetup and e2fsprogs first." >&2
  exit 2
fi

echo "DEVICE TO BE ERASED:"
lsblk -o NAME,PATH,SIZE,TYPE,FSTYPE,LABEL,MOUNTPOINT "$device"
echo
echo "WARNING: ALL DATA ON $device WILL BE PERMANENTLY ERASED."
read -r -p "Type exactly: ERASE $device : " confirmation
if [[ "$confirmation" != "ERASE $device" ]]; then
  echo "Confirmation did not match. Nothing was changed."
  exit 1
fi

mapper="kolibrix-persistence"
mountpoint="$(mktemp -d /mnt/kolibrix-persistence.XXXXXX)"
cleanup() {
  mountpoint -q "$mountpoint" 2>/dev/null && umount "$mountpoint" || true
  cryptsetup close "$mapper" 2>/dev/null || true
  rmdir "$mountpoint" 2>/dev/null || true
}
trap cleanup EXIT

cryptsetup luksFormat --type luks2 "$device"
cryptsetup open "$device" "$mapper"
mkfs.ext4 -F -L persistence "/dev/mapper/$mapper"
mount "/dev/mapper/$mapper" "$mountpoint"
printf '/ union\n' > "$mountpoint/persistence.conf"
sync
umount "$mountpoint"
cryptsetup close "$mapper"
rmdir "$mountpoint"
trap - EXIT

echo "Encrypted KolibriX persistence is ready on $device."
echo "Keep the LUKS passphrase safe; it cannot be reset to recover lost data."
