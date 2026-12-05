---
title: Loco
section: web
order: 50
roadmap: [Loco]
summary: A Rails-like framework on axum and SeaORM, with generators, migrations, auth and jobs. Version 1.4.
---

Loco is "Rails for Rust": a full-stack framework built on axum (HTTP) and SeaORM (database), with a CLI that generates apps, models, migrations, controllers, background workers, mailers and tasks. A new app comes with user registration, login with JWT, config per environment, and a test suite. This page uses Loco 1.4.0, and the example is a real generated app with one scaffold added.

## Commands

| You want to | Run |
|---|---|
| Install the CLIs | `cargo install loco`, `cargo install sea-orm-cli` (needed to generate models) |
| A new app | `loco new -n my-app --db sqlite --bg async --assets none` (`--db postgres`, `--assets serverside`) |
| Start the server | `cargo loco start` (port 5150 by default), `cargo loco watch` to restart on changes |
| CRUD for a resource | `cargo loco generate scaffold post title:string! content:text` |
| Public routes, no JWT | add `--no-auth` to the scaffold |
| Only a model or migration | `cargo loco generate model ..`, `cargo loco generate migration ..` |
| A controller, worker, mailer, task | `cargo loco generate controller ..`, `worker ..`, `mailer ..`, `task ..` |
| Apply migrations | `cargo loco db migrate`, then `cargo loco db entities` to regenerate entity files |
| Roll back, reset, check | `cargo loco db down`, `db reset`, `db status` |
| Seed data | `cargo loco db seed` (from `src/fixtures/*.yaml`) |
| List routes | `cargo loco routes` |
| Run a task | `cargo loco task user_create` |
| Check configuration | `cargo loco doctor` |
| Tests | `cargo test` (uses `config/test.yaml` and its own database) |

Field types for generators include `string`, `text`, `int`, `big_int`, `bool`, `decimal`, `date`, `tstz` (timestamp with time zone), `uuid`, `json`, `jsonb`, `enum`, and `references` for foreign keys. A trailing `!` makes the field required (NOT NULL); `^` makes it unique and required.

## What a generated app looks like

```text
my-app/
├── config/                development.yaml, test.yaml, production.yaml
├── migration/src/         one file per migration
├── src/
│   ├── app.rs             the Hooks impl: routes, workers, tasks, seeding
│   ├── controllers/       axum handlers plus a routes() function each
│   ├── models/            your logic; models/_entities/ is generated, do not edit
│   ├── dtos/              request and response types
│   ├── workers/  tasks/  mailers/  initializers/  fixtures/
│   └── bin/main.rs        the CLI entry point (cargo loco ...)
└── tests/                 request, model, task and worker tests
```

## The app and its routes

`src/app.rs` registers the routes of each controller. The output is `cargo loco routes` for this app, including the five routes the scaffold added under `/api/posts`.

{{example loco_routes}}

## The generated controller

Handlers are plain axum handlers. `auth::JWT` as an argument makes a route require a valid token, `State<AppContext>` gives the database connection, config and cache, and `query::paginate` handles `?page=` and `?page_size=`.

{{example loco_controller}}

## Migration and model

{{example loco_migration}}

`models/_entities/posts.rs` is regenerated from the database by `cargo loco db entities`. Your own logic goes in `models/posts.rs`, here a hook that sets `updated_at` on every update:

{{example loco_model}}

## Coming from Ruby or JavaScript

- If you know Rails, the map is direct: `rails new` is `loco new`, `rails g scaffold` is `cargo loco generate scaffold`, `rails db:migrate` is `cargo loco db migrate`, Active Record is SeaORM, Active Job is workers, Action Mailer is mailers, and rake tasks are tasks.
- The difference is that everything is compiled: a typo in a column or route is a build error, not a runtime one.

## Common errors

**"SeaORM CLI was not found (`sea-orm-cli`)".** Model and scaffold generators need it. Run `cargo install sea-orm-cli`.

**Errors about a missing `posts` module or entity after a scaffold.** Run `cargo loco db migrate && cargo loco db entities`, which writes `models/_entities/posts.rs`.

**401 Unauthorized on scaffolded routes.** They take `auth::JWT`. Log in through `/api/auth/login` and send `Authorization: Bearer <token>`, or regenerate with `--no-auth`.

**The app tries to use the wrong database.** `config/*.yaml` reads `DATABASE_URL` from the environment when it is set, and only falls back to the SQLite file when it is not.

## Under the hood

`cargo loco` is an alias for `cargo run --` on the app's own binary, so the CLI is your app: it boots the same `Hooks` implementation for `start`, `routes`, `task` and `db`. Routing is axum, so any axum extractor or tower middleware works inside Loco. The database layer is SeaORM, which runs on sqlx. Config files are Tera templates, which is how `get_env(name="DATABASE_URL", ...)` works.

## Links

- [Loco guide](https://loco.rs/docs/) and [docs.rs](https://docs.rs/loco-rs/1.4.0/loco_rs/)
- [SeaORM documentation](https://www.sea-ql.org/SeaORM/docs/index/)
