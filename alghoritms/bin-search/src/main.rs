fn main() {
    let mut Arr = [1, 4, 9, 19, 21, 46, 30, 60, 20, 87, 90, 22, 33, 40];
    println!("неотсортированный массив: {:?}", Arr);
    buble_sort(&mut Arr);

   let search_result = bin_search(&mut Arr);

    match search_result {
        Some(index) => {
            let value = Arr[index];
            println!("Элемент 30 найден на позиции с индексом: {}, со значением {}", index, value);
        },
        None => {
            println!("Элемент 30 не найден в массиве.");
        }
    }
}

fn buble_sort(Arr: &mut [i32]) {
    let n = Arr.len();

    for i in 0..n {
        for k in 0..n - i -1 {
            if Arr[k] > Arr[k + 1] {
                Arr.swap(k, k + 1)
            }
        }   
    }
}

fn bin_search(Arr: &mut [i32]) -> Option<usize> {
    let target = 30;
    let mut left = 0;
    let mut right = Arr.len() -1;

    while left  <= right {
        let mid = (left + right) / 2;
        
        if Arr[mid] == target{
            println!("отсортированный массив: {:?}", Arr);
            return Some(mid);
        } if Arr[mid] < target {
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }
    println!("не найдено совпадений");
    None
}


// function binarySearch(arr, target) {  
//     let left = 0;  
//     let right = arr.length - 1;  
//     while (left <= right) {  
//         const mid = Math.floor((left + right) / 2);  
//         if (arr[mid] === target) {  
//             return mid;  
//         }  
//         if (arr[mid] < target) {  
//             left = mid + 1;  
//         }  
//         else {  
//             right = mid - 1;  
//         }  
//     }  
//     return -1;  
// }