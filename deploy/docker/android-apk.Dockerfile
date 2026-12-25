# syntax=docker/dockerfile:1
# Builds the FleetOS Driver debug APK. Build context: apps/mobile
#   docker build -f deploy/docker/android-apk.Dockerfile --target out \
#     --output type=local,dest=apps/mobile/dist-apk apps/mobile
FROM eclipse-temurin:21-jdk-jammy AS apk

ENV ANDROID_HOME=/opt/android-sdk \
    ANDROID_SDK_ROOT=/opt/android-sdk \
    GRADLE_OPTS="-Dorg.gradle.daemon=false -Dorg.gradle.jvmargs=-Xmx2g"
ENV PATH=$PATH:/opt/android-sdk/cmdline-tools/latest/bin:/opt/android-sdk/platform-tools

RUN apt-get update \
 && apt-get install -y --no-install-recommends curl unzip ca-certificates gnupg \
 && curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
 && apt-get install -y --no-install-recommends nodejs \
 && rm -rf /var/lib/apt/lists/*

RUN mkdir -p /opt/android-sdk/cmdline-tools \
 && curl -fsSLo /tmp/tools.zip https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip \
 && unzip -q /tmp/tools.zip -d /opt/android-sdk/cmdline-tools \
 && mv /opt/android-sdk/cmdline-tools/cmdline-tools /opt/android-sdk/cmdline-tools/latest \
 && rm /tmp/tools.zip \
 && yes | sdkmanager --licenses > /dev/null \
 && sdkmanager "platform-tools" "platforms;android-35" "build-tools;35.0.0" > /dev/null

WORKDIR /app
COPY package.json ./
RUN npm install --no-audit --no-fund

COPY . .
RUN rm -rf android dist dist-apk \
 && npm run build \
 && npx cap add android \
 && sed -i 's/<application/<application android:usesCleartextTraffic="true"/' android/app/src/main/AndroidManifest.xml \
 && npx cap sync android \
 && cd android && ./gradlew assembleDebug --no-daemon --stacktrace

FROM scratch AS out
COPY --from=apk /app/android/app/build/outputs/apk/debug/app-debug.apk /fleetos-driver-debug.apk
