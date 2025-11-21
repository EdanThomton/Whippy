pub mod lexer;

use lexer::Lexer;

const TEST: &str = "

/// Checks if a type can be converted to string using `.to_string()`
generic<type T>
concept Stringable(inst: T) {
    inst.to_string() -> std::string;
}

/// prints a stringable type
generic<type T>
where T is Stringable
fun print(value: T) {
    std::println(value.to_string());
}

fun add_times_two(left: i64, right: i64) -> i64 {
    return 2 * (left + right);
}

generic<lifetime L; type T>
struct Vec {
    var ptr: Ptr<T>;
    var len: usize;

    generic<lifetime L; type T>
    public static fun new() -> L; Vec<T> {
        // c_malloc returns Ptr<void>
        val ptr: Ptr<T> = c_malloc(T::size).as_typed<T>();
        return Vec<T>{ptr, 0};
    }

    public volatile fun push(value: L; T) {
        this.len++;
        this.ptr = c_realloc(this.ptr, T::size * this.len).as_typed<T>();
    }

    public volatile fun pop() -> L; Option<T> {
        if(this.len == 0) {
            return Option::None;
        }
        this.len--;
        val popped_value: <L; T> = this.ptr[this.len].clone();
        this.ptr = c_realloc(this.ptr, T::size * this.len).as_typed<T>();
        return Option::Some(popped_value);
    }

    public volatile fun operator delete() {
        c_dealloc(this.ptr);
    }
}

fun capital(c: Char) -> Bool {
    return ('A'..'Z').contains(c);
}

fun main() {
    val v = 'c';

    match(v) {
        'a' -> print(\"a\");
        'b' -> print(\"b\");
        'c' -> print(\"c\");
        'd' | 'e' | 'f' -> print(\"def???\");
        '0'..'9' -> print(\"numerical\");
        is capital -> print(\"capital letter\");
         _  -> print(\"idk\");
    }
}

";

fn main() {

    let mut lexer = Lexer::new(TEST);
    let output = lexer.lex();

    println!("");
    for tok in output {
        print!("{:?}, ", tok);
    
    }
    println!("");
    println!("");

/*
    let mut cursor = Cursor::new(TEST);
    println!("{}", cursor.next());
    println!("{}", cursor.next());
    println!("{}", cursor.next());
    println!("{}", cursor.next());
    println!("{}", cursor.next());
    println!("{}", cursor.next());
*/
}
