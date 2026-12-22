# Rust Bài 2 — Kiểu Dữ Liệu, `const`, Tuple và Array

> Lộ trình 30 ngày học Rust — Day 2 (22/12/2026)
> Mục tiêu: chọn đúng kiểu số, dùng `const`, gom dữ liệu bằng tuple và array, truy cập phần tử bằng chỉ số.

---

# Phần 1: Tổng hợp kiến thức

## 1. Rust là ngôn ngữ có kiểu tĩnh

Trong Python, một biến có thể đổi kiểu thoải mái:

```python
x = 5
x = "hello"  # Python cho phép
```

Trong Rust, kiểu của biến được chốt lúc biên dịch và không đổi được bằng `mut`:

```rust
let mut x = 5;
x = "hello"; // LỖI: expected integer, found &str
```

Muốn đổi kiểu phải dùng shadowing như Bài 1:

```rust
let x = 5;
let x = "hello"; // biến mới, kiểu &str
```

## 2. Kiểu số nguyên

| Kiểu | Dấu | Khoảng giá trị | Dùng khi |
|---|---|---|---|
| `i8` / `i16` / `i32` / `i64` / `i128` | Có âm | `i32`: khoảng ±2,1 tỷ | Số có thể âm, mặc định là `i32` |
| `u8` / `u16` / `u32` / `u64` / `u128` | Chỉ dương | `u8`: 0–255, `u32`: 0–4,29 tỷ | Tuổi, số lượng, phút, điểm |
| `isize` / `usize` | Theo máy | Máy 64-bit thì 64-bit | Độ dài, chỉ số mảng — `.len()` trả `usize` |

Chọn kiểu theo bản chất dữ liệu:

```rust
let age: u8 = 19;          // tuổi không âm, nhỏ
let goal_minutes: u32 = 120;
let temperature: i32 = -5; // nhiệt độ có thể âm
```

### Tràn số (overflow)

Kiểu nhỏ chứa số quá lớn sẽ lỗi. Lúc biên dịch, hằng số vượt khoảng bị báo ngay:

```rust
let age: u8 = 300; // LỖI: 300 vượt quá 255
```

Khi chạy bản debug, cộng vượt giới hạn sẽ panic:

```rust
let mut x: u8 = 255;
x += 1; // panic: attempt to add with overflow
```

### Viết số cho dễ đọc

```rust
let money = 1_000_000; // dấu _ chỉ để dễ đọc, giá trị vẫn là 1000000
let byte = 255u8;      // hậu tố ghi rõ kiểu
```

## 3. Kiểu số thực

| Kiểu | Ý nghĩa |
|---|---|
| `f32` | Số thực 32-bit, ít chính xác hơn |
| `f64` | Số thực 64-bit, mặc định, nên dùng |

```rust
let score: f64 = 8.5;
let pi = 3.14; // tự suy ra f64
```

Số nguyên và số thực **không cộng trực tiếp** được, phải ép kiểu bằng `as`:

```rust
let a: u32 = 60;
let b: f64 = 120.0;
let percent = a as f64 / b * 100.0; // 50.0
```

Nhớ lại Bài 1: ép kiểu **trước** phép chia, không phải sau.

## 4. `bool` và `char`

```rust
let pass: bool = true;
let grade: char = 'A'; // char dùng dấu nháy đơn, đúng 1 ký tự
```

Phân biệt:

- `'A'` là `char` — một ký tự.
- `"A"` là `&str` — một chuỗi.

`bool` ép sang số nguyên được bằng `as`, đúng là `1`, sai là `0`:

```rust
let passed = (8.0 >= 5.0) as u32; // 1
```

Mẹo này dùng để đếm số môn đậu ở Bài 3 hôm nay.

## 5. Hằng số `const`

```rust
const PASS_SCORE: f64 = 5.0;
const GOAL_MINUTES: u32 = 120;
```

Quy tắc:

- Tên viết HOA, nối bằng `_`.
- Bắt buộc ghi kiểu.
- Giá trị phải biết trước lúc biên dịch, không lấy từ biến hay phép tính lúc chạy.
- Dùng cho ngưỡng, giới hạn cố định của chương trình.

| | `let` | `let mut` | `const` |
|---|---|---|---|
| Sửa giá trị | Không | Có | Không |
| Ghi kiểu | Tuỳ chọn | Tuỳ chọn | Bắt buộc |
| Tên | `snake_case` | `snake_case` | `SCREAMING_SNAKE_CASE` |

## 6. Tuple: gom nhiều kiểu khác nhau

Tuple giống tuple của Python: gom nhiều giá trị **khác kiểu** vào một biến, độ dài cố định.

```rust
let student: (&str, u8, f64, bool) = ("Songjag", 19, 8.5, true);
```

Truy cập bằng chỉ số `.0`, `.1`, `.2`... bắt đầu từ 0:

```rust
println!("{}", student.0); // Songjag
println!("{}", student.1); // 19
```

Hoặc tách ra thành từng biến (destructuring), giống Python:

```rust
let (name, age, score, pass) = student;
println!("{name} {age} {score} {pass}");
```

Tuple hợp khi gom một nhóm thông tin cố định, ví dụ một học viên, một toạ độ `(x, y)`.

## 7. Array: nhiều giá trị cùng kiểu

Array chứa nhiều giá trị **cùng kiểu**, độ dài cố định và là một phần của kiểu:

```rust
let scores: [f64; 4] = [7.5, 8.0, 9.0, 6.5];
//            ^^^  ^
//          kiểu  độ dài
```

Truy cập bằng chỉ số trong ngoặc vuông, bắt đầu từ 0:

```rust
println!("{}", scores[0]); // 7.5, phần tử đầu
println!("{}", scores[3]); // 6.5, phần tử cuối
println!("{}", scores.len()); // 4
```

Khác Python ở 2 điểm quan trọng:

1. **Không có chỉ số âm.** `scores[-1]` là lỗi. Phần tử cuối là `scores[scores.len() - 1]`.
2. **Truy cập vượt mảng sẽ panic** lúc chạy: `scores[4]` khi mảng chỉ có 4 phần tử (0–3) sẽ làm chương trình dừng với lỗi `index out of bounds`.

Array sửa được nếu khai báo `mut`:

```rust
let mut scores = [7.5, 8.0, 9.0];
scores[0] = 10.0;
```

Khi chưa học vòng lặp, cộng dồn bằng cách viết tay từng chỉ số:

```rust
let total = scores[0] + scores[1] + scores[2];
let average = total / scores.len() as f64;
```

Chú ý `scores.len()` là `usize`, muốn chia cho số thực phải ép `as f64`.

### Tuple hay Array?

| | Tuple | Array |
|---|---|---|
| Kiểu phần tử | Khác nhau được | Phải giống nhau |
| Truy cập | `.0`, `.1` | `[0]`, `[1]` |
| Ví dụ | `("Songjag", 19, 8.5)` | `[7.5, 8.0, 9.0]` |

---

# Phần 2: Đề bài tập

Làm cả 3 bài trong một file `src/main.rs`, mỗi bài một hàm riêng:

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

## Bài 1 — Nhỏ: tuple học viên

Khai báo tuple `student` gồm 4 phần tử: tên `"Songjag"` (`&str`), tuổi `19` (`u8`), điểm `8.5` (`f64`), đậu `true` (`bool`). Ghi rõ kiểu của tuple.

In tên và điểm bằng cách truy cập `.0` và `.2`. Sau đó tách tuple thành 4 biến `name`, `age`, `score`, `pass` rồi in đủ 4 thông tin.

Output mẫu:

```text
Tên: Songjag
Điểm: 8.5
Songjag - 19 tuổi - 8.5 điểm - đậu: true
```

## Bài 2 — Vừa: array điểm số

Khai báo array `scores` kiểu `[f64; 4]` gồm `7.5, 8.0, 9.0, 6.5`.

Tính và in:

- Số lượng điểm bằng `.len()`
- Điểm đầu tiên và điểm cuối cùng (điểm cuối lấy bằng chỉ số tính từ `.len()`, không gõ cứng số 3)
- Tổng điểm, cộng tay từng phần tử
- Điểm trung bình, nhớ ép kiểu khi chia

Output mẫu:

```text
Số môn: 4
Điểm đầu: 7.5
Điểm cuối: 6.5
Tổng điểm: 31
Trung bình: 7.75
```

## Bài 3 — Lớn: thống kê đậu/rớt

Yêu cầu:

- Hằng số `PASS_SCORE` kiểu `f64`, giá trị `5.0`.
- Array `scores` gồm 5 điểm: `8.0, 4.5, 9.0, 6.0, 3.5`.
- Tính tổng và điểm trung bình.
- Đếm số môn đậu: mỗi môn so với `PASS_SCORE`, ép kết quả `bool` sang `u32` bằng `as` rồi cộng lại.
- Số môn rớt = tổng số môn − số môn đậu.
- Biến `all_passed` kiểu `bool` cho biết đậu hết hay không.

Output mẫu:

```text
Điểm đậu: 5
Tổng điểm: 31
Trung bình: 6.2
Số môn đậu: 3
Số môn rớt: 2
Đậu hết: false
```

## Cách nộp bài

Chạy `cargo run`, gửi code `src/main.rs` kèm output. Nếu lỗi, gửi nguyên văn thông báo lỗi.

---

# Phần 3: Lỗi thường gặp ở bài này

1. **Chỉ số âm kiểu Python** — `scores[-1]` không tồn tại trong Rust. Dùng `scores[scores.len() - 1]`.
2. **Truy cập vượt mảng** — mảng 4 phần tử chỉ có chỉ số 0–3. `scores[4]` gây panic `index out of bounds`.
3. **Quên ép kiểu khi chia** — `total / scores.len()` lỗi vì `f64` không chia cho `usize`. Viết `total / scores.len() as f64`.
4. **Nhầm `char` và `&str`** — `'A'` là ký tự, `"A"` là chuỗi.
5. **`const` thiếu kiểu hoặc tên thường** — phải `const PASS_SCORE: f64 = 5.0;`.
6. **Tuple truy cập bằng ngoặc vuông** — tuple dùng `.0`, array mới dùng `[0]`.

---

# Phần 4: Đáp án mẫu

<details>
<summary>Bấm để xem đáp án (chỉ xem sau khi đã tự làm)</summary>

```rust
fn bai1() {
    let student: (&str, u8, f64, bool) = ("Songjag", 19, 8.5, true);

    println!("Tên: {}", student.0);
    println!("Điểm: {}", student.2);

    let (name, age, score, pass) = student;
    println!("{name} - {age} tuổi - {score} điểm - đậu: {pass}");
}

fn bai2() {
    let scores: [f64; 4] = [7.5, 8.0, 9.0, 6.5];

    let total = scores[0] + scores[1] + scores[2] + scores[3];
    let average = total / scores.len() as f64;

    println!("Số môn: {}", scores.len());
    println!("Điểm đầu: {}", scores[0]);
    println!("Điểm cuối: {}", scores[scores.len() - 1]);
    println!("Tổng điểm: {total}");
    println!("Trung bình: {average}");
}

fn bai3() {
    const PASS_SCORE: f64 = 5.0;

    let scores: [f64; 5] = [8.0, 4.5, 9.0, 6.0, 3.5];

    let total = scores[0] + scores[1] + scores[2] + scores[3] + scores[4];
    let average = total / scores.len() as f64;

    let passed_count = (scores[0] >= PASS_SCORE) as u32
        + (scores[1] >= PASS_SCORE) as u32
        + (scores[2] >= PASS_SCORE) as u32
        + (scores[3] >= PASS_SCORE) as u32
        + (scores[4] >= PASS_SCORE) as u32;

    let failed_count = scores.len() as u32 - passed_count;
    let all_passed: bool = failed_count == 0;

    println!("Điểm đậu: {PASS_SCORE}");
    println!("Tổng điểm: {total}");
    println!("Trung bình: {average}");
    println!("Số môn đậu: {passed_count}");
    println!("Số môn rớt: {failed_count}");
    println!("Đậu hết: {all_passed}");
}

fn main() {
    bai1();
    bai2();
    bai3();
}
```

</details>

---

# Checklist Day 2

- [ x ] Chọn được kiểu số nguyên có dấu/không dấu theo dữ liệu
- [ x ] Biết `f64` là số thực mặc định, ép kiểu bằng `as` trước khi tính
- [ x ] Phân biệt `char` (`'A'`) và `&str` (`"A"`)
- [ x ] Khai báo đúng `const` tên HOA kèm kiểu
- [ x ] Tạo tuple, truy cập `.0` và tách biến bằng destructuring
- [ x ] Tạo array, dùng `.len()`, lấy phần tử cuối không gõ cứng chỉ số
- [ x ] Chạy được `cargo run` ra đúng output cả 3 bài
