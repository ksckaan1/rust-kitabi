// ANCHOR: here
struct QuitMessage; // birim struct
struct MoveMessage {
    x: i32,
    y: i32,
}
struct WriteMessage(String); // demet struct
struct ChangeColorMessage(i32, i32, i32); // demet struct
// ANCHOR_END: here

fn main() {}
