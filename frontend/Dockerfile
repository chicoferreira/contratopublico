FROM oven/bun:1.5 AS builder
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY . .
RUN bun --bun run build

FROM oven/bun:1.5 AS deps
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --production --frozen-lockfile --ignore-scripts

FROM oven/bun:1.5
WORKDIR /app
COPY --from=builder /app/build build/
COPY --from=deps /app/node_modules node_modules/
COPY package.json .
ENV NODE_ENV=production
CMD ["bun", "--bun", "run", "build/index.js"]
