---
title: askama
section: app-libs
order: 40
roadmap: [Web Development]
summary: Jinja-style HTML templates compiled into Rust and checked at build time. Version 0.16.
---

askama compiles Jinja-like templates into Rust code at build time. A struct holds the data, `#[derive(Template)]` points at the template, and `render()` returns the HTML string. Variables and methods used in the template are checked by the compiler, and HTML is escaped automatically. This page uses askama 0.16.1.

## Cheat sheet

| You want to | Write |
|---|---|
| A template from a file | `#[derive(Template)] #[template(path = "cart.html")] struct Cart { .. }` (in `templates/`) |
| An inline template | `#[template(source = "..", ext = "html")]` |
| Render | `page.render()?` |
| A variable | `{{ user.name }}`, method calls work: `{{ items.len() }}` |
| Conditions | `{% if x %} .. {% else if y %} .. {% else %} .. {% endif %}` |
| Loops | `{% for item in items %} .. {% endfor %}`, `loop.index`, `loop.first` |
| Filters | `{{ name\|upper }}`, `{{ "{:.2}"\|format(price) }}`, `{{ html\|safe }}` |
| Layouts | `{% extends "base.html" %}` with `{% block content %}{% endblock %}` |
| Includes and macros | `{% include "nav.html" %}`, `{% macro button(label) %}` |
| Trim whitespace | `{%-` and `-%}` |
| Return it from axum | `Html(page.render()?)`, or derive `askama_web::WebTemplate` |

## Rendering a template

{{example askama_basics}}

## Coming from Ruby or JavaScript

- The syntax is Jinja2 or Liquid, close to ERB with different delimiters. The difference is that a template is compiled into your binary, so a misspelled variable is a build error, and templates cannot be edited without rebuilding.

## Common compiler errors

**"no field `nmae` on type `&CartPage`".** The template uses a field the struct does not have. The error points into the template.

**"template not found".** File templates are looked up in `templates/` next to `Cargo.toml` by default; configure other folders in `askama.toml`.

**Double-escaped HTML.** Content that is already HTML is escaped again. Mark trusted values with `|safe`.

## Under the hood

The derive parses the template at compile time and generates an `impl Template` whose `render_into` writes the literal text and the escaped values straight into a buffer. There is no template interpreter at run time, which makes rendering fast.

## Links

- [askama book](https://askama.readthedocs.io/) and [docs.rs](https://docs.rs/askama/0.16.1/askama/)
