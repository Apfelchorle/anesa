adb install out/anesa-x86_64.apk
adb logcat -c
adb shell am start -W -n com.github.apfelchorle.anesa/.MainActivity
sleep 45
echo "PID=$(adb shell pidof com.github.apfelchorle.anesa)"
adb shell dumpsys activity activities | grep -i 'mResumedActivity\|topResumedActivity'
adb logcat -d > logcat.txt
echo '--- crashes and app messages ---'
grep -E -A25 'FATAL EXCEPTION|Fatal signal|panicked|ANR in' logcat.txt | head -150
echo '--- app log ---'
grep -E 'RustStdoutStderr|Tauri|chromium|rustls|anesa' logcat.txt | grep -v 'PackageManager' | head -80
adb exec-out screencap -p > screen.png
echo "SCREEN_BEGIN"; python3 -c "import base64;print(base64.b64encode(open('screen.png','rb').read()).decode())" | fold -w 4000; echo "SCREEN_END"
