#!/usr/bin/env bash
set -euo pipefail
umask 077
fail() { printf '%s\n' "$*" >&2; exit 1; }
[[ $(uname -s) == Linux && $(uname -m) == x86_64 ]] || fail 'Linux x86_64 required'
[[ $# == 6 ]] || fail 'Usage: operator.sh build KIND CANDIDATE COMPANION VERIFIER EVIDENCE | inspect KIND TRANSFER COMPANION TRUSTED_RECORD_SHA256 EVIDENCE'
mode=$1; kind=$2
case "$kind" in
 linux-headless) count=30; args=(--headless);;
 linux-desktop) count=31; args=();;
 *) fail 'Unsupported kind';;
esac
[[ $mode == build || $mode == inspect ]] || fail 'Unsupported mode'
# Trusted local tools, no concurrent writers or Git/Cargo configuration overrides.
# Reject symlink components before canonicalization, including relative paths.
safe_path() {
 python3 - "$1" "$2" <<'PY'
import os, stat, sys
p, typ = sys.argv[1:]
p = os.path.abspath(p)
# Reject lexical parent traversal to avoid hiding symlink components.
if '..' in sys.argv[1].split(os.sep):
    raise SystemExit('Parent traversal rejected')
parts = p.split(os.sep)[1:]
cur = '/'
for i, part in enumerate(parts):
    cur = os.path.join(cur, part)
    st = os.lstat(cur)
    if stat.S_ISLNK(st.st_mode):
        raise SystemExit('Symlink rejected')
    if i < len(parts)-1 and not stat.S_ISDIR(st.st_mode):
        raise SystemExit('Non-directory ancestor')
if typ == 'dir':
    if not os.path.isdir(p): raise SystemExit('Expected directory')
else:
    if not stat.S_ISREG(st.st_mode): raise SystemExit('Expected regular file')
    if typ == 'single' and st.st_nlink != 1: raise SystemExit('Hardlink rejected')
print(p)
PY
}
hash() { local value; value=$(sha256sum < "$1"); printf '%s\n' "${value%% *}"; }
equal_hash() { [[ $2 =~ ^[a-f0-9]{64}$ && $1 == "$2" ]] || fail 'SHA-256 mismatch'; }
candidate_sha=904fe94cbcd6cdc07852601a943e3ad8c55b496e
tool_sha=ea15979b6b9e8c305fd2dd8b87288b23cec83a10
verifier_sha=8ed787260774975d0de6f1e261f852d63546778f
tool_lock=e8a489f9ad90cf1e42398f76575994e797e18ade45b16ef9895cdc34187c9858
checkout() {
 local root=$1 sha=$2 tree=$3 lock=$4 expected=$5
 [[ $(git -C "$root" rev-parse HEAD) == "$sha" ]] || fail 'Wrong checkout SHA'
 [[ $(git -C "$root" rev-parse 'HEAD^{tree}') == "$tree" ]] || fail 'Wrong checkout tree'
 [[ -z $(git -C "$root" status --porcelain --untracked-files=no) ]] || fail 'Dirty tracked checkout'
 safe_path "$root/$lock" single >/dev/null
 equal_hash "$(hash "$root/$lock")" "$expected"
}
check_tool() { checkout "$tool" "$tool_sha" 096898a8e2d3c0d77834cb4c2910dc7ae7fbe0aa tools/t008-package-verifier/Cargo.lock "$tool_lock"; }
check_candidate() { checkout "$candidate" "$candidate_sha" b2157293aae2eee023c58316d17a7e4082747bd6 Cargo.lock 982f589e909363f90e2fb65506f854254fbf95fb5c9c7fc5cd2b13b00556d8d3; }
check_verifier() { checkout "$verifier" "$verifier_sha" f2b3094cf17a8a293f9a25b2e7406169fc504c43 tools/t008-package-verifier/Cargo.lock "$tool_lock"; }
tool=$(safe_path "$4" dir)
check_tool
if [[ $mode == build ]]; then
 candidate=$(safe_path "$3" dir)
 verifier=$(safe_path "$5" dir)
 check_candidate
 check_verifier
 [[ ! -e $candidate/target && ! -L $candidate/target && ! -e $candidate/dist && ! -L $candidate/dist ]] || fail 'Fresh candidate checkout required'
else
 transfer=$(safe_path "$3" dir)
 trusted=$5
 [[ $trusted =~ ^[a-f0-9]{64}$ ]] || fail 'Independent lowercase record digest required'
fi
parent=$(safe_path "$(dirname -- "$6")" dir)
evidence="$parent/$(basename -- "$6")"
mkdir -m 700 -- "$evidence" || fail 'Fresh evidence directory required'
# Ensure newly created evidence directory does not alias input roots.
safe_path "$evidence" dir >/dev/null
build_tool() {
 local root=$1 bin=$2 manifest source before
 manifest="$root/tools/t008-package-verifier/Cargo.toml"
 cargo test --locked --manifest-path "$manifest" >&2
 cargo build --locked --manifest-path "$manifest" --bin "$bin" >&2
 source="$root/tools/t008-package-verifier/target/debug/$bin"
 safe_path "$source" file >/dev/null
 before=$(hash "$source")
 cp --no-clobber -- "$source" "$evidence/$bin"
 safe_path "$evidence/$bin" single >/dev/null
 equal_hash "$(hash "$source")" "$before"
 equal_hash "$(hash "$evidence/$bin")" "$before"
}
build_tool "$tool" abt-operator-packages
check_tool
companion="$evidence/abt-operator-packages"
name="AI-Book-Translator-0.9.5-$kind-x86_64.tar.gz"
record="$evidence/$kind.abt-record"
if [[ $mode == build ]]; then
 build_tool "$verifier" abt-package-verifier
 check_verifier
 "$companion" preflight "$candidate" > "$evidence/preflight.json"
 python3 - "$evidence/preflight.json" "$candidate_sha" <<'PY'
import json,sys
r=json.load(open(sys.argv[1]))
assert r['status']=='PREFLIGHT_ONLY' and r['candidate']==sys.argv[2]
PY
 bash "$candidate/scripts/build-linux.sh" "${args[@]}"
 check_candidate
 package="$candidate/dist/$name"
 safe_path "$package" single >/dev/null
 safe_path "$package.sha256" single >/dev/null
 "$companion" capture "$kind" "$candidate" "$record" > "$evidence/package.json"
 safe_path "$record" single >/dev/null
 cli=$(hash "$(safe_path "$candidate/target/release/ai-book-translator" file)")
 desktop=''
 if [[ $kind == linux-desktop ]]; then desktop=$(hash "$(safe_path "$candidate/target/release/translator-desktop" file)"); fi
 trusted=$(hash "$record")
 # Check packager sidecar independently, without interpreting a path from it.
 printf '%s  dist/%s\n' "$(hash "$package")" "$name" | cmp - "$package.sha256"
else
 record="$transfer/$kind.abt-record"
 package="$transfer/$name"
 safe_path "$record" single >/dev/null
 safe_path "$package" single >/dev/null
 equal_hash "$(hash "$record")" "$trusted"
 "$companion" inspect "$record" "$trusted" "$package" > "$evidence/package.json"
 cli=''; desktop=''
fi
check_tool
if [[ $mode == build ]]; then check_candidate; check_verifier; fi
# Native hash/size checks are independent of Rust's parser. JSON is parsed, never evaluated as shell.
python3 - "$evidence" "$mode" "$kind" "$name" "$trusted" "$(hash "$package")" "$(stat -c %s -- "$package")" "$cli" "$desktop" "$count" "$candidate_sha" "$tool_sha" "$verifier_sha" "$(hash "$companion")" <<'PY'
import datetime,json,os,platform,subprocess,sys
e,mode,kind,name,record,digest,size,cli,desktop,count,candidate,tool,verifier,tool_digest=sys.argv[1:]
with open(os.path.join(e,'package.json')) as f: r=json.load(f)
expected={'schema':1,'candidate':candidate,'verifier_core':verifier,'kind':kind,'package_name':name,'record_sha256':record,'package_sha256':digest,'size':int(size),'operator_package_status':'NOT_RUN','operator_uat_executed':0,'merge_authorized':False,'release_authorized':False}
if mode=='build':
    expected.update(status='BUILD_DIGESTS_CAPTURED_ONLY',cli_sha256=cli,desktop_sha256=desktop or None)
else:
    expected.update(status='STATIC_ARCHIVE_VERIFIED_ONLY',file_count=int(count),negative_controls=2)
for k,v in expected.items():
    if k not in r or type(r[k]) is not type(v) or r[k]!=v: raise SystemExit('Unexpected observation: '+k)
summary=dict(schema=1,scope='LINUX_OPERATOR_OBSERVATIONS_ONLY',mode=mode,utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),os_version=platform.release(),architecture=platform.machine(),rustc=subprocess.check_output(['rustc','-Vv'],text=True).splitlines(),cargo=subprocess.check_output(['cargo','-V'],text=True).strip(),candidate=candidate,companion=tool,verifier=verifier,companion_binary_sha256=tool_digest,packages=[r],operator_package_status='NOT_RUN',operator_uat_executed=0,merge_authorized=False,release_authorized=False)
with open(os.path.join(e,'observations.json'),'x') as f: json.dump(summary,f,indent=2); f.write('\n')
PY
printf '%s\n' 'ABT-T008-LINUX-OPERATOR-OBSERVATIONS-ONLY'
