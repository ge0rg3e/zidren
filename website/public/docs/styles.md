# Styling

## Scoped CSS

```zidren
<p class="note">New project</p>

<style>
  .note { color: #ff5714 }
  @media (max-width: 600px) {
    .note { font-size: 14px }
  }
</style>
```

An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.

## Inline global CSS

Put shared CSS or compiled Tailwind in `app/global.css`. Zidren inlines it before scoped rules. Remove duplicate stylesheet links.

Use `url(/inter.woff2)` for `public/` assets. Relative URLs resolve against the page. Compile Tailwind first. Zidren minifies production CSS.

## Conditional classes

Use `class:name={condition}` on an HTML element to add a CSS class when a boolean expression is true. When the binding and the class have the same name, `class:active` is shorthand for `class:active={active}`.

```zidren
<script>
  let mut active = false
</script>

<button class="filter" class:active class:is-idle={!active}
        aria-pressed={active} onclick={() => active = !active}>
  Favorites
</button>

<style>
  .filter { padding: .6rem 1rem; border: 0; border-radius: .5rem }
  .active { background: #5535be; color: white }
  .is-idle { background: #f1eefe; color: #5535be }
</style>
```

Zidren keeps the base `class` value first and appends enabled classes in source order. Each name appears once. A false directive leaves a matching base class intact. Use an explicit condition for hyphenated names like `is-idle`. Pass a boolean prop to apply a directive inside a component.

Server rendering evaluates classes on each request. In hybrid and client modes, changing the binding also updates the element in place. Use the same binding for `aria-pressed` to expose the button state to assistive technology.

## Styles across routes

Zidren collects the CSS of the current route, its layouts and every component they reference, including nested components, slots and conditional branches. Each template contributes its rules once. This works the same way in development and production. A form action can reveal another branch without downloading more CSS.

A `:global(...)` selector can affect the whole document while its template is in use. Put application-wide rules in `app/routes/layout.zidren`. The custom `404.zidren` and `500.zidren` pages use their own CSS and the root layout.

## External stylesheets

Put compiled CSS in `public/site.css` and reference it in the root layout. When using Tailwind, include the project's .zidren templates in your CSS build.

```zidren
<link rel="stylesheet" href="/site.css" />
<slot />
```
