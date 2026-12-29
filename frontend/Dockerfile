FROM node:24-alpine AS build
WORKDIR /app
RUN npm install -g pnpm@9.15.0
COPY package.json pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY . .
ARG VITE_API_URL=http://localhost:8080
ENV VITE_API_URL=$VITE_API_URL
RUN pnpm build

FROM nginxinc/nginx-unprivileged:1.29-alpine
ARG VITE_API_URL=http://localhost:8080
ENV API_ORIGIN=$VITE_API_URL
# The image fills in ${API_ORIGIN} at startup and leaves nginx's own variables alone.
ENV NGINX_ENVSUBST_FILTER=^API_ORIGIN$
COPY nginx.conf.template /etc/nginx/templates/default.conf.template
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 3000
