"""Read-only checks for a local build, a GitHub draft, or public Apple silicon Latest."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

REPO = "d100000/AI-Helper"
ROOT = Path(__file__).resolve().parents[4]


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def digest(file):
    return "sha256:" + hashlib.sha256(file.read_bytes()).hexdigest()


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/{path}"]))


def verify_local(tag, folder, notes, base_url, tmp):
    prefix = f"AI-Helper-{tag}-macOS-aarch64"
    dmg, archive = prefix + ".dmg", prefix + ".app.tar.gz"
    payloads = [dmg, archive, "latest.json", "latest.json.sig"]
    files = {name: folder / name for name in [*payloads, "SHA256SUMS.txt"]}
    require(not folder.is_symlink() and set(folder.iterdir()) == set(files.values()),
            "Expected exactly five Apple silicon artifacts")
    for file in files.values():
        require(not file.is_symlink() and file.is_file() and file.stat().st_size, file.name)
    hashes = {name: digest(file) for name, file in files.items()}
    sums = [f"{hashes[name][7:]}  {name}" for name in payloads]
    require(sorted(files["SHA256SUMS.txt"].read_text().splitlines()) == sorted(sums),
            "SHA256SUMS.txt does not match the four payloads")
    before_link = notes.split("](", 1)[0]
    require(all(word in before_link for word in ("仅支持 Apple 芯片", "Intel（英特尔）", "不再", "安装包", "更新"))
            and f"]({base_url}{dmg})" in notes, "Check compatibility notice and versioned DMG link")
    manifest = json.loads(files["latest.json"].read_text())
    require(manifest["version"] == tag[1:] and list(manifest["platforms"]) == ["darwin-aarch64"],
            "Wrong update version or platform")
    platform = manifest["platforms"]["darwin-aarch64"]
    require(platform["url"] == base_url + archive, "Wrong update URL")
    signature = tmp / "archive.sig"
    signature.write_text(platform["signature"])
    rust = ROOT / "src-tauri"
    verifier = rust / "target/aarch64-apple-darwin/release/examples/verify-update-artifact"
    for name, sig in [("latest.json", files["latest.json.sig"]), (archive, signature)]:
        subprocess.run([verifier, files[name], sig, rust / "macos-updater.pub"], check=True)
    print(f"{tag} local files, checksums, manifest and update signatures verified", flush=True)
    return files, hashes


def verify_remote(args, notes, base_url, files, hashes, tmp):
    sha = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    release = api("releases/latest" if args.latest else f"releases/{args.draft_id}")
    require(release["tag_name"] == args.tag and release["target_commitish"] == sha,
            "Release does not target the expected tag and commit")
    require(release["draft"] == (not args.latest) and not release["prerelease"], "Incorrect release status")
    require(release["body"].replace("\r\n", "\n").strip() == notes, "Release body differs from notes")
    if args.latest:
        require(api(f"git/ref/tags/{args.tag}")["object"]["sha"] == sha, "Remote tag commit differs")
    assets = release["assets"]
    require(sorted(a["name"] for a in assets) == sorted(files), "Incorrect remote asset list")
    for asset in assets:
        name = asset["name"]
        require(asset["state"] == "uploaded" and asset["size"] == files[name].stat().st_size
                and asset["digest"] == hashes[name], f"Remote asset mismatch: {name}")
        if args.latest:
            url = base_url + name
            require(asset["browser_download_url"] == url, f"Wrong URL for {name}")
            subprocess.run(["curl", "-q", "-fsSL", "--proto", "=https", "--proto-redir", "=https",
                            "--retry", "4", "--retry-all-errors", "--connect-timeout", "15",
                            "--max-time", "180", "-o", tmp / name, url], check=True)
            require(digest(tmp / name) == hashes[name], f"Public download mismatch: {name}")
            print(f"Public download verified: {name}", flush=True)
    print("GitHub Latest verified" if args.latest else "GitHub draft verified", release["id"], sha)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--draft-id", type=int)
    mode.add_argument("--latest", action="store_true")
    args = parser.parse_args()
    version = json.loads((ROOT / "package.json").read_text())["version"]
    require(re.fullmatch(r"v\d+\.\d+\.\d+-macos\.[1-9]\d*", args.tag)
            and args.tag.startswith(f"v{version}-macos."), "Expected v<package version>-macos.N")
    notes = (ROOT / "docs/releases" / f"{args.tag}.md").read_text().strip()
    base_url = f"https://github.com/{REPO}/releases/download/{args.tag}/"
    with tempfile.TemporaryDirectory() as work:
        tmp = Path(work)
        files, hashes = verify_local(args.tag, ROOT / "release" / args.tag, notes, base_url, tmp)
        if args.latest or args.draft_id is not None:
            verify_remote(args, notes, base_url, files, hashes, tmp)


if __name__ == "__main__":
    main()
