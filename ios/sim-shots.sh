#!/bin/sh
# Runs the simulator build on several iPhones and an iPad, one after another, and keeps
# what each showed: Home with a song playing, then now playing (the lyrics), as
# screenshots, with the app's log. Used by .github/workflows/ios.yml.
#
#   sim-shots.sh <app dir> <out dir>
#
# Each device is picked by its name from the simulators the runner has; one that isn't
# there is skipped (and said so). The song: the first search result for $SONG.
set -u
app=$1
out=$2
bundle=io.github.grapedjuice.ytm-rs.ios
song=${SONG:-Jay Chou 晴天}
mkdir -p "$out"

# The udid of a device of the newest iOS whose name matches the regex $1 (the last such,
# usually the newest model), or nothing.
pick() {
    xcrun simctl list devices available --json | python3 -c '
import json, re, sys
want = re.compile(sys.argv[1])
devs = json.load(sys.stdin)["devices"]
for rt, ds in sorted(devs.items(), reverse=True):
    found = [d for d in ds if "iOS" in rt and want.fullmatch(d["name"])]
    if found:
        print(found[-1]["udid"])
        sys.exit()
' "$1"
}

# One launch on $udid, called $2 in the files, with the extra environment in $3...
run() {
    udid=$1
    name=$2
    shift 2
    xcrun simctl terminate "$udid" "$bundle" 2>/dev/null
    env SIMCTL_CHILD_RUST_LOG=warn,ytm_rs=info SIMCTL_CHILD_RUST_BACKTRACE=1 SIMCTL_CHILD_YTM_SMOKE="$song" "$@" \
        xcrun simctl launch --terminate-running-process --stdout="$PWD/$out/$name.out.txt" --stderr="$PWD/$out/$name.log.txt" "$udid" "$bundle"
    # Time to load Home, find the song, start it and fetch its lyrics.
    sleep 40
    xcrun simctl io "$udid" screenshot "$out/$name.png"
    xcrun simctl spawn "$udid" launchctl list | grep -q "$bundle" || echo "!! $name: the app is no longer running"
}

for device in "SE:iPhone SE.*" "Pro:iPhone [0-9]+ Pro" "ProMax:iPhone [0-9]+ Pro Max" "iPadAir:iPad Air.*" "iPad:iPad \(.*"; do
    tag=${device%%:*}
    want=${device#*:}
    udid=$(pick "$want")
    if [ -z "$udid" ]; then
        echo "-- no simulator matching \"$want\"; skipped"
        continue
    fi
    echo "-- $tag: $want ($udid)"
    xcrun simctl bootstatus "$udid" -b >/dev/null
    xcrun simctl install "$udid" "$app"
    run "$udid" "$tag-home" SIMCTL_CHILD_YTM_PAGE=home
    run "$udid" "$tag-lyrics" SIMCTL_CHILD_YTM_PAGE=home SIMCTL_CHILD_YTM_NOWPLAYING=1
    tail -n 15 "$out/$tag-lyrics.log.txt" 2>/dev/null
    xcrun simctl shutdown "$udid"
done
cp ~/Library/Logs/DiagnosticReports/ytm-rs*.ips "$out/" 2>/dev/null && echo "-- crash report saved" || echo "-- no crash report"
exit 0
