import { createApp } from "vue";
import { createPinia } from "pinia";
import { createVuetify } from "vuetify";
import * as components from "vuetify/components";
import * as directives from "vuetify/directives";
import "vuetify/styles";
import "@mdi/font/css/materialdesignicons.css";
import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/inter/700.css";
import "./styles/main.scss";
import App from "./App.vue";
import router from "./router";
import { aliases, mdi } from "vuetify/iconsets/mdi";

const vuetify = createVuetify({
  components,
  directives,
  icons: {
    defaultSet: "mdi",
    aliases,
    sets: { mdi },
  },
  theme: {
    defaultTheme: "sjt",
    themes: {
      sjt: {
        dark: false,
        colors: {
          primary: "#2563eb",
          secondary: "#475569",
          background: "#f8fafc",
          surface: "#ffffff",
          error: "#dc2626",
        },
      },
    },
  },
});
createApp(App).use(createPinia()).use(router).use(vuetify).mount("#app");
