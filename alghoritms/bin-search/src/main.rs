use std::io;

fn main() {
    let mut arr = [1, 4, 9, 19, 21, 46, 30, 60, 20, 87, 90, 22, 33, 40];
    println!("неотсортированный массив: {:?}", arr);
    buble_sort(&mut arr);

    match get_target() {
        Ok(target) => {
             let search_result = bin_search(&mut arr, target);
             match search_result {
                Some(index) => {
                    let value = arr[index];
                    println!("Элемент {} найден на позиции с индексом: {}, со значением {}", target, index, value);
                },
                None => {
                    println!("Элемент {} не найден в массиве.", target);
                }
            }
        },
        Err(_) => {
            println!("Введите корректное число");
        }
    }
}

fn buble_sort(arr: &mut [i32]) {
    let n = arr.len();

    for i in 0..n {
        for k in 0..n - i -1 {
            if arr[k] > arr[k + 1] {
                arr.swap(k, k + 1)
            }
        }   
    }
}

fn bin_search(arr: &mut [i32], target: i32) -> Option<usize> {
    let mut left = 0;
    let mut right = arr.len() -1;

    while left  <= right {
        let mid = (left + right) / 2;
        
        if arr[mid] == target{
            println!("отсортированный массив: {:?}", arr);
            return Some(mid);
        } if arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
    println!("не найдено совпадений");
    None
}

fn get_target() -> io::Result<i32> {
    loop {
        println!("введите число:");
        let mut target = String::new();
        io::stdin().read_line(&mut target);

        match target.trim().parse::<i32>() {
            Ok(i) => {
                return Ok(i);
            }
            Err(_) => {
                println!("Введите число");
            }
        }
    }
}
