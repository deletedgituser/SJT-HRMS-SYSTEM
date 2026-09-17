import { createRouter, createWebHashHistory } from "vue-router";
import type { RouteMeta } from "../types/navigation";
import { useAuthStore } from "../stores/auth";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/setup",
      component: () => import("../views/auth/FirstLaunchSetupView.vue"),
      meta: { requiresSetup: true } satisfies RouteMeta,
    },
    {
      path: "/login",
      component: () => import("../views/auth/LoginView.vue"),
      meta: { requiresGuest: true } satisfies RouteMeta,
    },
    { path: "/", redirect: "/dashboard" },
    {
      path: "/dashboard",
      component: () => import("../views/dashboard/DashboardView.vue"),
      meta: { requiresAuth: true, title: "Dashboard" } satisfies RouteMeta,
    },
    {
      path: "/assessments",
      component: () => import("../views/assessments/AssessmentsView.vue"),
      meta: { requiresAuth: true, title: "Assessments" } satisfies RouteMeta,
    },
    {
      path: "/assessments/new",
      component: () => import("../views/assessments/AssessmentEditorView.vue"),
      meta: {
        requiresAuth: true,
        title: "Assessment Editor",
      } satisfies RouteMeta,
    },
    {
      path: "/assessments/:id/edit",
      component: () => import("../views/assessments/AssessmentEditorView.vue"),
      meta: {
        requiresAuth: true,
        title: "Assessment Editor",
      } satisfies RouteMeta,
    },
    {
      path: "/assessments/:id/preview",
      component: () => import("../views/assessments/AssessmentPreviewView.vue"),
      meta: { requiresAuth: true, title: "Assessment Preview" } satisfies RouteMeta,
    },
    {
      path: "/sessions",
      component: () => import("../views/sessions/SessionsView.vue"),
      meta: { requiresAuth: true, title: "Sessions" } satisfies RouteMeta,
    },
    {
      path: "/sessions/:id",
      component: () => import("../views/sessions/SessionHistoryView.vue"),
      meta: { requiresAuth: true, title: "Session History" } satisfies RouteMeta,
    },
    {
      path: "/sessions/setup",
      component: () => import("../views/sessions/SessionSetupView.vue"),
      meta: { requiresAuth: true, title: "Session Setup" } satisfies RouteMeta,
    },
    {
      path: "/session/control",
      component: () => import("../views/sessions/SessionControlView.vue"),
      meta: {
        requiresAuth: true,
        title: "Operator Control",
      } satisfies RouteMeta,
    },
    {
      path: "/candidate-display",
      component: () => import("../views/candidate/CandidateDisplayView.vue"),
      meta: {
        requiresAuth: true,
        title: "Candidate Display",
      } satisfies RouteMeta,
    },
    {
      path: "/settings",
      component: () => import("../views/settings/SettingsView.vue"),
      meta: { requiresAuth: true, title: "Settings" } satisfies RouteMeta,
    },
    {
      path: "/settings/account",
      component: () => import("../views/settings/AccountSettingsView.vue"),
      meta: { requiresAuth: true, title: "Account" } satisfies RouteMeta,
    },
    {
      path: "/settings/change-password",
      component: () => import("../views/settings/ChangePasswordView.vue"),
      meta: {
        requiresAuth: true,
        title: "Change Password",
      } satisfies RouteMeta,
    },
    {
      path: "/about",
      component: () => import("../views/about/AboutView.vue"),
      meta: { requiresAuth: true, title: "About" } satisfies RouteMeta,
    },
    {
      path: "/:pathMatch(.*)*",
      component: () => import("../views/errors/NotFoundView.vue"),
      meta: { title: "Page Not Found" } satisfies RouteMeta,
    },
  ],
});

router.beforeEach(async (to) => {
  if (to.path === "/candidate-display") return true;
  const auth = useAuthStore();
  await auth.initialize();
  if (auth.setupRequired && to.path !== "/setup") return "/setup";
  if (!auth.setupRequired && to.path === "/setup")
    return auth.authenticated ? "/dashboard" : "/login";
  if (to.meta.requiresGuest && auth.authenticated) return "/dashboard";
  if (to.meta.requiresAuth && !auth.authenticated)
    return { path: "/login", query: { redirect: to.fullPath } };
  return true;
});

export default router;
