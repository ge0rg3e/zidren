# UI kit

The CLI copies six editable components into `app/components`. Each file contains its own styles. You can change markup, props and interactions in your project.

## Install components

```sh
zidren ui list
zidren ui add Panel Button Field Switch Alert Disclosure
```

Ask for just the files you need. If the selection includes an unknown name or an existing component, resolve the conflict before retrying.

## Props and slots

| Component | Required props | Content |
| --- | --- | --- |
| Panel | None | Optional `title` defaults to Overview. Slots for title, status, body and actions |
| Button | `href` | Link text with an arrow |
| Field | `name`, `label` | Optional placeholder defaults to the label. Use `bind:value` to share edits |
| Switch | `label`, `name` | Native switch with an optional `bind:checked` binding |
| Alert | `title` | Message with a dismiss button |
| Disclosure | `title` | Text inside native details |

```zidren
<Panel title="Workspace">
  <Field name="team" label="Team name" placeholder="Studio" />
  <Switch label="Weekly summary" name="digest" />
  <Disclosure title="Who receives it?">Workspace owners.</Disclosure>
  <Button href="/settings">Open settings</Button>
</Panel>
<Alert title="Welcome">Choose a name to get started.</Alert>
```

Create the destination with `zidren make page settings`. For [form actions](/docs/handlers.md), use a native submit button. The kit's Button renders a link. An unchecked Switch omits its field when the form submits.

See [named slots](/docs/components.md#named-slots-and-fallback-content) and [component bindings](/docs/components.md#two-way-component-bindings) to customize these controls.

## Customize the theme

Set CSS variables on a parent in your layout. Each component reads the variables it uses and supplies a fallback.

```zidren
<div class="workspace"><slot /></div>

<style>
  .workspace {
    --z-panel: #18181b;
    --z-text: #f7f7f8;
    --z-border: #343438;
    --z-accent: #ff6729;
    --z-on-accent: #120c08;
  }
</style>
```
