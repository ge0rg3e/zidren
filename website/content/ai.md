# AI guide

## Choose a format

- [Full manual](/docs.md) includes every guide and code example in one Markdown document.
- [llms.txt](/llms.txt) lists individual Markdown URLs for selective retrieval.
- [llms-full.txt](/llms-full.txt) contains the same text as the full manual.

Open any documentation page and choose **Copy Markdown** to paste just that topic into a chat. Use the Markdown link for a raw response without HTML or JavaScript.

## Prompt for a coding assistant

```text
Build [describe your app] with Zidren.
Read https://zidren.org/llms.txt and follow the relevant guides.
Run zidren check and test the changed routes with zidren dev.
```

## Check generated code

Verify props, action names, form fields and loader keys against the templates. Test both direct visits and form submissions. Review generated Rust and SQL before building.
