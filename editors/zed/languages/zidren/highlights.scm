(comment) @comment
((tag_name) @tag (#match? @tag "^[a-z]"))
((tag_name) @type (#match? @type "^[A-Z]"))
((tag_name) @keyword (#match? @keyword "^zidren:"))
(attribute_name) @attribute
(attribute_directive) @keyword
(attribute_modifier) @keyword
(quoted_attribute_value) @string
["<" "</" ">" "/>" "{" "}"] @punctuation.bracket
["#" ":" "/"] @punctuation.special
"=" @operator
(block_start_tag tag: _ @keyword)
(block_end_tag tag: _ @keyword)
(block_tag tag: _ @keyword)
(each_start "as" @keyword)
