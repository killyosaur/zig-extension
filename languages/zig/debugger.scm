(variable_declaration
  (identifier) @debug-variable
  (#not-eq? @debug-variable "_"))

(assignment_expression
  left: (identifier) @debug-variable
  (#not-eq? @debug-variable "_"))

(assignment_expression
  right: (identifier) @debug-variable)

(initializer_list
  (identifier) @debug-variable)

(field_initializer
  (identifier) @debug-variable)

(for_statement
  (identifier) @debug-variable)

(if_statement
  condition: (identifier) @debug-variable)

(while_statement
  condition: (identifier) @debug-variable)

(for_expression
  (identifier) @debug-variable)

(switch_expression
  (identifier) @debug-variable)

(if_expression
  condition: (identifier) @debug-variable)

(while_expression
  condition: (identifier) @debug-variable)

(if_type_expression
  condition: (identifier) @debug-variable)

(while_type_expression
  condition: (identifier) @debug-variable)

(for_type_expression
  (identifier) @debug-variable)

(binary_expression
  (identifier) @debug-variable)

(catch_expression
  (identifier) @debug-variable)

(unary_expression
  argument: (identifier) @debug-variable)

; Receiver of a field access, index or call: `foo.bar`, `foo[i]`, `foo.bar()`
(suffix_expression
  head: (identifier) @debug-variable)

; Arguments to function calls and builtins
(arguments
  (identifier) @debug-variable)

(parameter
  name: (identifier) @debug-variable)

(parenthesized_expression
  (identifier) @debug-variable)

(payload
  (identifier) @debug-variable
  (#not-eq? @debug-variable "_"))

(index_expression
  index: (identifier) @debug-variable)

(range_expression
  (identifier) @debug-variable)

(break_expression
  (identifier) @debug-variable)

(continue_expression
  (identifier) @debug-variable)

(return_expression
  (identifier) @debug-variable)

(try_expression
  (identifier) @debug-variable)

(switch_case
  "=>"
  (identifier) @debug-variable)

(block) @debug-scope

(function_declaration) @debug-scope
