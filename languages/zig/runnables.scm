; Tag unit tests
((test_declaration
  (string
    (string_content) @name @ZIG_TEST_NAME)) @run
  (#set! tag zig-test))

((test_declaration
  (identifier) @name @ZIG_TEST_NAME) @run
  (#set! tag zig-test))

; Tag main
((function_declaration
  name: (identifier) @_name) @run
  (#eq? @_name "main")
  (#set! tag zig-build-run)
  (#set! tag zig-run))

; Tag build steps declared in build.zig: `b.step("name", "description")`
((suffix_expression
  (field_expression
    (field_identifier) @_method)
  .
  arguments: (arguments
    .
    (string
      (string_content) @name @ZIG_BUILD_STEP)
    .
    (string))) @run
  (#eq? @_method "step")
  (#set! tag zig-build-step))
