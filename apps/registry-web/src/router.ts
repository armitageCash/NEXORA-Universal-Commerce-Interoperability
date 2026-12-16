import { createRootRoute, createRoute, createRouter } from '@tanstack/vue-router'
import Root from './routes/Root.vue'
import SearchPage from './features/search/SearchPage.vue'
import EntityPage from './features/entities/EntityPage.vue'

const rootRoute = createRootRoute({ component: Root })

const searchRoute = createRoute({ getParentRoute: () => rootRoute, path: '/', component: SearchPage })
const entityRoute = createRoute({ getParentRoute: () => rootRoute, path: '/entities/$ncpId', component: EntityPage })

const routeTree = rootRoute.addChildren([searchRoute, entityRoute])

export const router = createRouter({ routeTree })

declare module '@tanstack/vue-router' {
  interface Register {
    router: typeof router
  }
}
