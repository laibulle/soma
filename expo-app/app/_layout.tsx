import { useEffect } from "react";
import { Platform } from "react-native";
import { Stack } from "expo-router";
import { StatusBar } from "expo-status-bar";

function useWebCastLauncher() {
  useEffect(() => {
    if (Platform.OS !== "web") return;
    // Insert a hidden google-cast-launcher element for the SDK
    if (!document.querySelector("google-cast-launcher")) {
      const el = document.createElement("google-cast-launcher");
      el.style.position = "fixed";
      el.style.top = "-100px";
      el.style.opacity = "0";
      el.style.pointerEvents = "none";
      document.body.appendChild(el);
    }
  }, []);
}

export default function RootLayout() {
  useWebCastLauncher();

  return (
    <>
      <StatusBar style="light" />
      <Stack
        screenOptions={{
          headerShown: false,
          contentStyle: { backgroundColor: "#020617" },
          animation: "fade",
        }}
      />
    </>
  );
}
