# Rust Bài 1 — Biến, `mut`, Shadowing và Kiểu Dữ Liệu

> Lộ trình 30 ngày học Rust — Day 1 (21/12/2026)
> Mục tiêu: khai báo biến đúng kiểu, biết khi nào dùng `mut`, khi nào dùng shadowing, và tránh lỗi chia số nguyên.

---

# Phần 1: Tổng hợp kiến thức

## 1. Khai báo biến bằng `let`

Trong Python, gán biến viết trực tiếp:

```python
x = 5
x = 6
```

Trong Rust phải dùng `let`, và biến **mặc định không sửa được** (immutable):

```rust
let x = 5;
x = 6; // LỖI: cannot assign twice to immutable variable
```

Ghi nhớ: `let` = tạo biến. Không có `mut` thì biến chỉ đọc.

## 2. Biến sửa được: `let mut`

Muốn thay đổi giá trị sau khi khai báo, thêm `mut`:

```rust
let mut score = 5;
score += 3;      // score = 8
score = score * 2; // score = 16
```

Lưu ý: `mut` chỉ cho phép **đổi giá trị**, không đổi được **kiểu dữ liệu**:

```rust
let mut x = 5;
x = "hello"; // LỖI: expected integer, found &str
```

## 3. Shadowing: tạo biến mới che biến cũ

Khai báo lại cùng tên bằng `let` lần nữa gọi là **shadowing**:

```rust
let score = 5;
let score = score + 3; // biến score MỚI, giá trị 8
let score = score * 2; // biến score MỚI nữa, giá trị 16
println!("{score}");   // 16
```

Điểm khác `mut`:

| | `mut` | Shadowing |
|---|---|---|
| Bản chất | Sửa giá trị của biến cũ | Tạo biến mới, che biến cũ |
| Đổi kiểu dữ liệu | Không được | Được |
| Cú pháp | `score += 3;` | `let score = ...;` |

Ví dụ shadowing đổi kiểu — rất hay dùng:

```rust
let spaces = "   ";        // kiểu &str
let spaces = spaces.len(); // kiểu usize, giá trị 3
```

### Shadowing trong scope con

Biến shadow trong cặp `{}` chỉ sống trong scope đó, ra ngoài biến cũ hiện lại:

```rust
let mut score = 5;
score += 3; // 8
{
    let score = score * 2;
    println!("{score}"); // 16
}
println!("{score}"); // 8
```

## 4. Kiểu dữ liệu cơ bản

| Kiểu | Ý nghĩa | Ví dụ |
|---|---|---|
| `i32` | Số nguyên có dấu (mặc định) | `let a: i32 = -5;` |
| `u32` | Số nguyên không dấu | `let b: u32 = 120;` |
| `u8` | Số nguyên 0–255, hợp cho tuổi | `let age: u8 = 19;` |
| `f64` | Số thực (mặc định) | `let s: f64 = 8.5;` |
| `bool` | Đúng/sai | `let ok: bool = true;` |
| `char` | Một ký tự | `let c: char = 'A';` |
| `&str` | Chuỗi cố định | `let name: &str = "Songjag";` |
| `usize` | Số nguyên dùng cho độ dài, chỉ số | kết quả của `.len()` |

Rust thường tự suy ra kiểu, nhưng khi học nên ghi rõ kiểu để hiểu mình đang làm gì:

```rust
let name: &str = "Songjag";
let age: u8 = 19;
let avg_score: f64 = 8.5;
let pass: bool = true;
```

Quy tắc đặt tên biến: `snake_case` (chữ thường, nối bằng `_`). Ví dụ `avg_score`, không viết `avgScore`.

## 5. Hằng số: `const`

Giá trị không bao giờ thay đổi và biết trước khi biên dịch thì dùng `const`. Bắt buộc ghi kiểu, tên viết HOA:

```rust
const GOAL_MINUTES: u32 = 120;
```

Phân biệt nhanh:

- `let` — biến thường, không sửa được.
- `let mut` — biến sửa được.
- `const` — hằng số, tên viết HOA, luôn phải ghi kiểu.

## 6. In ra màn hình: `println!`

`println!` là macro (có dấu `!`). Chèn biến trực tiếp trong chuỗi bằng `{}`:

```rust
let name = "Songjag";
let age = 19;
println!("Tên: {name}");
println!("Tuổi: {age}");
```

In số thực với số chữ số thập phân cố định:

```rust
let percent = 50.0;
println!("Hoàn thành: {percent:.1}%"); // Hoàn thành: 50.0%
```

## 7. Hàm

Hàm bắt buộc có cặp ngoặc `()` sau tên, kể cả khi không có tham số:

```rust
fn bai1() {
    // code
}

fn main() {
    bai1(); // gọi hàm
}
```

Viết `fn bai1 {` thiếu `()` là lỗi biên dịch.

## 8. Lỗi kinh điển: chia số nguyên

Trong Python, `60 / 120` cho `0.5`. Trong Rust, hai số nguyên chia nhau vẫn ra số nguyên:

```rust
let studied: u32 = 60;
let goal: u32 = 120;
let percent = studied / goal * 100; // 0 * 100 = 0, SAI
```

Muốn ra số thực phải ép kiểu bằng `as` **trước khi chia**:

```rust
let percent = studied as f64 / goal as f64 * 100.0; // 50.0, ĐÚNG
```

Ghi nhớ: Rust không tự đổi kiểu như Python. Khác kiểu là phải tự ép bằng `as`.

---

# Phần 2: Đề bài tập

Làm cả 3 bài trong một file `src/main.rs`, mỗi bài một hàm riêng, gọi đủ trong `main`:

```rust
fn bai1() {
    // code bài 1
}

fn bai2() {
    // code bài 2
}

fn bai3() {
    // code bài 3
}

fn main() {
    bai1();
    bai2();
    bai3();
}
```

## Bài 1 — Nhỏ: hồ sơ học viên

Khai báo các biến:

- `name` kiểu `&str`, giá trị `"Songjag"`
- `age` kiểu `u8`, giá trị `18`, là biến sửa được
- `avg_score` kiểu `f64`, giá trị `8.5`
- `pass` kiểu `bool`, giá trị `true`

Sau đó tăng `age` thêm 1 rồi in ra đúng mẫu:

```text
Tên: Songjag
Tuổi: 19
Điểm: 8.5
Đậu: true
```

## Bài 2 — Vừa: `mut` và shadowing

Viết code sao cho:

1. `score` bắt đầu bằng `5` và sửa được.
2. Cộng thêm `3` vào `score`.
3. Trong một scope con `{ }`, dùng **shadowing** tạo `score` mới bằng `score * 2`, in ra trong scope.
4. Ra khỏi scope, in lại `score` bên ngoài.
5. Khai báo `spaces` là chuỗi `"   "` gồm 3 dấu cách, dùng shadowing đổi thành độ dài của nó bằng `.len()`, rồi in ra.

Output mẫu:

```text
Điểm trong shadowing: 16
Điểm sau khi cộng: 8
Số dấu cách: 3
```

## Bài 3 — Lớn: theo dõi mục tiêu học Rust

Yêu cầu:

- Hằng số `GOAL_MINUTES` kiểu `u32`, giá trị `120`.
- Biến `studied` sửa được, bắt đầu `25`, sau đó cộng thêm `35`.
- Biến `sessions` giá trị `3`.
- Tính `remaining` là số phút còn thiếu.
- Tính `percent` kiểu `f64` là phần trăm đã học. Dùng shadowing để đổi `studied` từ số nguyên sang số thực trước khi chia.
- Biến `done` kiểu `bool` cho biết đã đạt mục tiêu chưa.
- In đúng mẫu, phần trăm lấy 1 chữ số thập phân:

```text
Mục tiêu: 120 phút
Đã học: 60 phút trong 3 buổi
Còn lại: 60 phút
Hoàn thành: 50.0%
Đã xong: false
```

## Cách nộp bài

Chạy:

```bash
cargo run
```

Gửi code `src/main.rs` kèm output. Nếu lỗi, gửi nguyên văn thông báo lỗi — đọc lỗi cũng là một phần bài học.

---

# Phần 3: Lỗi thường gặp khi học

1. **Quên `()` sau tên hàm** — `fn bai1 {` là sai, phải `fn bai1() {`.
2. **Gán thẳng kết quả cuối** — ví dụ `age = 19` luôn thay vì `let mut age = 18; age += 1;`. Đáp án đúng nhưng không luyện được `mut`.
3. **Chia số nguyên** — `60 / 120 = 0` trong Rust. Ép `as f64` trước khi chia.
4. **Gán sai kiểu** — gán `false` vào biến `f64`, hoặc viết `1:f64` đều không hợp lệ. Số thực viết là `1.0`, `100.0`.
5. **Dùng `let` cho hằng số** — mục tiêu cố định thì `const GOAL_MINUTES: u32 = 120;`, tên viết HOA.
6. **Tên biến camelCase** — Rust dùng `snake_case`: `avg_score`, không phải `avgScore`.

---

# Phần 4: Đáp án mẫu

<details>
<summary>Bấm để xem đáp án (chỉ xem sau khi đã tự làm)</summary>

```rust
fn bai1() {
    let name: &str = "Songjag";
    let mut age: u8 = 18;
    age += 1;

    let avg_score: f64 = 8.5;
    let pass: bool = true;

    println!("Tên: {name}");
    println!("Tuổi: {age}");
    println!("Điểm: {avg_score}");
    println!("Đậu: {pass}");
}

fn bai2() {
    let mut score = 5;
    score += 3;

    {
        let score = score * 2;
        println!("Điểm trong shadowing: {score}");
    }

    println!("Điểm sau khi cộng: {score}");

    let spaces = "   ";
    let spaces = spaces.len();
    println!("Số dấu cách: {spaces}");
}

fn bai3() {
    const GOAL_MINUTES: u32 = 120;

    let mut studied: u32 = 25;
    studied += 35;

    let sessions = 3;
    let remaining = GOAL_MINUTES - studied;
    let done: bool = studied >= GOAL_MINUTES;

    let studied = studied as f64;
    let percent: f64 = studied / GOAL_MINUTES as f64 * 100.0;

    println!("Mục tiêu: {GOAL_MINUTES} phút");
    println!("Đã học: {studied:.0} phút trong {sessions} buổi");
    println!("Còn lại: {remaining} phút");
    println!("Hoàn thành: {percent:.1}%");
    println!("Đã xong: {done}");
}

fn main() {
    bai1();
    bai2();
    bai3();
}
```

</details>

---

# Checklist Day 1

- [x] Biết `let` tạo biến không sửa được, `let mut` mới sửa được
- [x] Phân biệt được `mut` (sửa giá trị) và shadowing (tạo biến mới, đổi được kiểu)
- [x] Khai báo được `&str`, `u8`, `u32`, `f64`, `bool`
- [x] Biết `const` viết HOA và bắt buộc ghi kiểu
- [x] Biết chia số nguyên ra số nguyên, phải ép `as f64` trước khi chia
- [x] Chạy được `cargo run` ra đúng output cả 3 bài
