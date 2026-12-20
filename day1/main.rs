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