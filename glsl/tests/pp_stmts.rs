use glsl::parser::Parse;
use glsl::syntax;

#[test]
fn pp_stmts() {

  let r = syntax::TranslationUnit::parse(
    "
    int test = NUMBER;
    void main() {
        #define a 42
        int x = a + NUMBER;
    }
    ",
  );

}
