// найдите в массиве два числа которые дают в сумме t

const NUMS: [i32; 5] = [2,7,3,10,4];
const T: i32 = 5;

fn main() {
    for i in 0..NUMS.len() {
        for k in ( i + 1 )..NUMS.len(){
            if NUMS[i] + NUMS[k] == T{
                println!("{:?}", [i, k]);
                return;
            }
        }
    }
    println!("результатов нету")
}
