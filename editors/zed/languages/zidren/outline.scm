(script_element (start_tag (tag_name) @name)) @item
(style_element (start_tag (tag_name) @name)) @item
((element (start_tag (tag_name) @name)) @item (#match? @name "^[A-Z]|^main$"))
((self_closing_tag (tag_name) @name) @item (#match? @name "^[A-Z]|^zidren:"))
