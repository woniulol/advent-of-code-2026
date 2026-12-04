fn main() {
    // red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
    //
    // rgbrgbrgbr
    // -> 3 instructions: rgb -> cutoff automatically
    //
    // ?rv
    // -> ? can be any color -> 2 instructions: vr -> vrvrvr...
    //
    // o??v? ??y
    // ovyvv ovyvv -> 5 instructions: ovyvv
    //
    // ??bg?v??
    // vvbg vvbg -> 4

    // try to split the entire line from 1 -> len(line)
    // for each split, handle the remainder
    // fill the ?
    // compare to see if possible

    let mut cost = 0;

    for line in std::fs::read_to_string("data/day4.txt").unwrap().lines() {
        // println!("{line}");
        let mut chunks: Vec<Vec<u8>> = vec![];

        for chunk_size in 1..line.len() + 1 {
            let mut res = vec![b'?'; chunk_size];
            // println!("{:?}", res);

            chunks = line
                .as_bytes()
                .chunks(chunk_size)
                .map(|chunk| chunk.to_vec())
                .collect();

            // println!("{:?}", chunks);

            if chunks.last().unwrap().len() != chunk_size {
                let incomplete_chunk = chunks.pop().unwrap();
                for (i, byte) in incomplete_chunk.iter().enumerate() {
                    if *byte != b'?' {
                        *res.get_mut(i).unwrap() = *byte;
                    }
                }
            }

            let mut chunk_count = 0;
            let chunk_len = chunks.len();
            for chunk in chunks {
                // println!("{:?}", chunk);
                let mut byte_count = 0;

                for (i, byte) in chunk.iter().enumerate() {
                    if *byte != b'?' {
                        if *res.get(i).unwrap() == b'?' {
                            res[i] = *byte;
                            byte_count += 1;
                        } else if *res.get(i).unwrap() == *byte {
                            byte_count += 1;
                        } else {
                            break;
                        }
                    } else {
                        byte_count += 1;
                    }
                }

                // println!("{:?}", byte_count);
                if byte_count == chunk_size {
                    chunk_count += 1;
                }
            }

            // println!("{:?}", chunk_count);
            if chunk_count == chunk_len {
                cost += chunk_size;
                break;
            }
        }
    }

    println!("{cost}");
}
