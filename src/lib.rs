pub fn block_merge_sort<T: Ord>(slice: &mut [T]) {
    let buffer_size = (slice.len() as f64).sqrt().ceil() as usize * 2;

    let (buffer, sorting) = extract_buffer_stable(slice, buffer_size);

    if buffer.len() < buffer_size {
        // 値の種類数が 2√N 未満の場合は Lazy Stable Sort をする
        lazy_stable_sort(slice);
        return;
    }



    todo!();
}

/// 種類数が O(sqrt N) の配列を O(N log N) 時間 O(1) 空間で安定ソートする
fn lazy_stable_sort<T: Ord>(slice: &mut [T]) {
    // ボトムアップにマージ
    let mut block_size = 1;
    while block_size < slice.len() {
        // ブロックサイズ×2 がスライスに収まる範囲
        for end in (block_size * 2 ..= slice.len()).step_by(block_size * 2) {
            let start = end - block_size * 2;
            merge_without_buffer(&mut slice[start .. end], block_size);
        }

        // 中途半端なところ
        let rest = slice.len() % (block_size * 2);
        if rest > block_size {
            let start = slice.len() - rest;
            merge_without_buffer(&mut slice[start ..], block_size);
        }

        block_size *= 2;
    }
}

/// 未ソートの配列とバッファの最大長を与えると、 unique な値のうち最初に現れるものを最大 limit 個取り出す
/// 計算量: O(slice.len() + limit^2)
fn extract_buffer_stable<T: Ord>(slice: &mut [T], limit: usize) -> (&mut [T], &mut [T]) {
    let mut sorted_len = 1;
    let mut sorted_start = 0;
    for u in 1 .. slice.len() {
        if sorted_len >= limit {
            break;
        }
        // 挿入する位置を検索
        let insert_at = slice[sorted_start ..][.. sorted_len].partition_point(|x| x < &slice[u] );
        // unique なら挿入
        if insert_at == sorted_len || slice[u] < slice[sorted_start + insert_at] {
            // バッファを挿入する要素の直前に移動する
            slice[sorted_start .. u].rotate_left(sorted_len);
            sorted_start = u - sorted_len;
            sorted_len += 1;
            // 要素をバッファの適切な位置に移動する
            slice[sorted_start + insert_at ..= u].rotate_right(1);
        }
    }

    // バッファを先頭に移動する
    slice[0 .. sorted_start + sorted_len].rotate_right(sorted_len);

    slice.split_at_mut(sorted_len)
}

/// 計算量: O(min^2 + max) where min, max = minmax(bound, slice.len() - bound)
fn merge_without_buffer<T: Ord>(mut slice: &mut [T], mut bound: usize) {
    // マージテク
    if bound < slice.len() - bound {
        // 左のブロックを右に統合する
        while bound > 0 {
            let index = slice[bound ..].partition_point(|x| x < &slice[0] );
            if index != 0 {
                slice[.. bound + index].rotate_left(bound);
                slice = &mut slice[index ..];
            }
            if slice.len() == bound {
                break;
            }
            let shift = (1 .. bound).find(|&s| slice[s] > slice[bound] ).unwrap_or(bound);
            slice = &mut slice[shift ..];
            bound -= shift;
        }
    } else {
        // 右のブロックを左に統合する
        while slice.len() - bound > 0 {
            let index = slice[.. bound].partition_point(|x| x <= &slice[slice.len() - 1] );
            if index != bound {
                let len2 = slice.len() - bound;
                slice[index ..].rotate_right(len2);
                slice = &mut slice[.. index + len2];
                bound = index;
            }
            if bound == 0 {
                break;
            }
            let shift = (1 .. slice.len() - bound).find(|&s| slice[bound - 1] > slice[slice.len() - 1 - s] ).unwrap_or(slice.len() - bound);
            let new_len = slice.len() - shift;
            slice = &mut slice[.. new_len];
        }
    }
}