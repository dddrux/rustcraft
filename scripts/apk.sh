#!/usr/bin/env bash
# Uso: ./scripts/apk.sh <pasta com librc_client.so> <abi>   -> <pasta>/rustcraft.apk (assinado com chave de debug)
set -euo pipefail
cd "$(dirname "$0")/.."
out=$1; abi=$2
die() { echo "  APK: $1" >&2; exit 1; }

sdk=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}
if [[ -z $sdk ]]; then for d in "$HOME/Android/Sdk" /usr/lib/android-sdk; do [[ -d $d ]] && { sdk=$d; break; }; done; fi
tool() {   # no SDK (build-tools mais novo) ou no PATH
  local f; f=$(ls "$sdk"/build-tools/*/"$1" 2>/dev/null | sort -V | tail -1 || true)
  [[ -n $f ]] || f=$(command -v "$1" || true)
  [[ -n $f ]] || die "falta '$1' (instale Android SDK Build-Tools, ou: sudo apt install aapt zipalign apksigner)"
  echo "$f"
}
aapt2=$(tool aapt2); zipalign=$(tool zipalign); apksigner=$(tool apksigner)
jar=$(ls "$sdk"/platforms/android-*/android.jar 2>/dev/null | sort -V | tail -1 || true)
[[ -n $jar ]] || die "falta android.jar (SDK Platform, ou: sudo apt install android-sdk-platform-23); defina ANDROID_HOME"
command -v zip >/dev/null || die "falta zip (sudo apt install zip)"
command -v keytool >/dev/null || die "falta keytool (sudo apt install default-jdk)"

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/a" "$tmp/l/lib/$abi"
cp -r assets "$tmp/a/assets"
cp "$out/librc_client.so" "$tmp/l/lib/$abi/"
# o Android só deixa executar o que vem em lib/ com nome lib*.so
if [[ -f $out/libffmpeg.so ]]; then cp "$out/libffmpeg.so" "$tmp/l/lib/$abi/"; fi
( cd "$tmp/a" && { echo "# $(date +%s)"; find assets -type f | sort; } > filelist.txt )

cat > "$tmp/AndroidManifest.xml" <<'X'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="org.rustcraft.client" android:versionCode="1" android:versionName="0.1">
  <uses-sdk android:minSdkVersion="23" android:targetSdkVersion="33"/>
  <uses-permission android:name="android.permission.INTERNET"/>
  <application android:label="Rustcraft" android:icon="@mipmap/ic_launcher" android:hasCode="false" android:extractNativeLibs="true">
    <activity android:name="android.app.NativeActivity" android:exported="true"
        android:screenOrientation="sensorLandscape"
        android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|keyboard|keyboardHidden|navigation|uiMode"
        android:theme="@android:style/Theme.NoTitleBar.Fullscreen">
      <meta-data android:name="android.app.lib_name" android:value="rc_client"/>
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
X

sed -i "s/versionCode=\"1\"/versionCode=\"${RC_VERSION:-1}\"/; s/versionName=\"0.1\"/versionName=\"0.1.${RC_VERSION:-0}\"/" "$tmp/AndroidManifest.xml"

mkdir -p "$tmp/res/mipmap-xxxhdpi"; cp assets/icon/icon.png "$tmp/res/mipmap-xxxhdpi/ic_launcher.png"
"$aapt2" compile --dir "$tmp/res" -o "$tmp/res.zip"

"$aapt2" link -o "$tmp/base.apk" "$tmp/res.zip" --manifest "$tmp/AndroidManifest.xml" -I "$jar" -A "$tmp/a"
( cd "$tmp/l" && zip -q -r ../base.apk lib )
"$zipalign" -f -p 4 "$tmp/base.apk" "$tmp/aligned.apk"
ks=$HOME/.android/debug.keystore
if [[ ! -f $ks ]]; then
  mkdir -p "$HOME/.android"
  keytool -genkeypair -keystore "$ks" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug" >/dev/null 2>&1
fi
"$apksigner" sign --ks "$ks" --ks-pass pass:android --out "$out/rustcraft.apk" "$tmp/aligned.apk"
"$apksigner" verify "$out/rustcraft.apk"
echo "  APK: $out/rustcraft.apk"
