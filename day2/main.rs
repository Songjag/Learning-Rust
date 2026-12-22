fn bai1(){
    let name:&str="Songjag";
    let age:i32=19;
    let score:f64=8.5;
    let pass:bool=true;
    let students:(&str,i32,f64,bool)=(name,age,score,pass);
    println!("Student:");
    println!("Name:{0}",students.0);
    println!("Age:{0}",students.1);
    println!("Score:{0}",students.2);
    println!("Pass:{0}",students.3);
}
fn bai2() {
    let scores: [f64; 4] = [7.5, 8.0, 9.0, 6.5];

    let mut sum = 0.0;
    for i in 0..scores.len() {
        sum += scores[i];
    }
    let avg: f64 = sum / scores.len() as f64;

    println!("Số môn: {}", scores.len());
    println!("Điểm đầu: {}", scores[0]);
    println!("Điểm cuối: {}", scores[scores.len() - 1]);
    println!("Tổng điểm: {sum}");
    println!("Trung bình: {avg}");
}
fn bai3() {
    const PASS_SCORE: f64 = 5.0;

    let scores: [f64; 5] = [8.0, 4.5, 9.0, 6.0, 3.5];

    let mut sum = 0.0;
    let mut passed_count: u32 = 0;

    for i in 0..scores.len() {
        sum += scores[i];
        passed_count += (scores[i] >= PASS_SCORE) as u32;
    }

    let avg: f64 = sum / scores.len() as f64;
    let failed_count = scores.len() as u32 - passed_count;
    let all_passed: bool = failed_count == 0;

    println!("Điểm đậu: {PASS_SCORE}");
    println!("Tổng điểm: {sum}");
    println!("Trung bình: {avg}");
    println!("Số môn đậu: {passed_count}");
    println!("Số môn rớt: {failed_count}");
    println!("Đậu hết: {all_passed}");
}
fn main(){
    bai1();
    bai2();
    bai3();
}