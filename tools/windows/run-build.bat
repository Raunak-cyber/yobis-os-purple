@echo off
title YOBIS OS Purple - building ISO (do not close)
echo Building YOBIS OS Purple. This window must stay open (30-90 minutes).
echo Live log: E:\YOBIS\RELEASES\build-live.log
echo.
wsl -d Debian -u root -e bash -c "mkdir -p /mnt/e; mountpoint -q /mnt/e || mount -t drvfs E: /mnt/e; tr -d '\r' < /mnt/e/YOBIS/DISTRO/run-build-wsl.sh > /tmp/yobis-run.sh; bash /tmp/yobis-run.sh"
echo.
echo Finished. Check E:\YOBIS\RELEASES
pause
