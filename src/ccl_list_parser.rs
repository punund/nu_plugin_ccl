use nu_protocol::{Span, Value};
use nu_protocol::record;

#[derive(Debug)]
struct Item {
    value: String,
    children: Vec<Item>,
}

pub fn parse_ccl_string_as_list(s: &str, span: Span) -> Option<Value> {
    let lines: Vec<&str> = s.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return None;
    }

    // Check if it looks like a vertical list (all lines start with optional space + '=')
    for line in &lines {
        let trimmed = line.trim_start();
        if !trimmed.starts_with('=') {
             return None;
        }
    }

    let mut idx = 0;
    
    // Heuristic: If first line has 0 indent (from start of string), and second line has >0 indent,
    // it implies the first line's indentation was stripped by the parser (serde_ccl).
    // We infer the "intended" base indentation from the second line, assuming they are siblings.
    let mut fixup_first_indent = 0;
    if lines.len() > 1 {
        // Check indents
        let mut i0_calc = 0;
        for c in lines[0].chars() { if c.is_whitespace() { i0_calc += 1; } else { break; } }
        
        let mut i1_calc = 0;
        for c in lines[1].chars() { if c.is_whitespace() { i1_calc += 1; } else { break; } }
        
        if i0_calc == 0 && i1_calc > 0 {
            fixup_first_indent = i1_calc;
        }
    }
    
    let fixup = if fixup_first_indent > 0 { Some(fixup_first_indent) } else { None };
    let parsed_items = parse_lines(&lines, 0, &mut idx, fixup);
    
    let values: Vec<Value> = parsed_items.into_iter().map(|i| item_to_value(i, span)).collect();
    Some(Value::list(values, span))
}

fn parse_lines(lines: &[&str], current_indent: usize, index: &mut usize, fixup_first_indent: Option<usize>) -> Vec<Item> {
    let mut items = Vec::new();
    while *index < lines.len() {
        let line_idx = *index;
        let line = lines[line_idx];
        
        // Determine indent
        let mut indent = 0;
        if line_idx == 0 {
            if let Some(fix_indent) = fixup_first_indent {
                 indent = fix_indent;
            }
        } else {
            for c in line.chars() {
                if c.is_whitespace() {
                    indent += 1;
                } else {
                    break;
                }
            }
        }
        
        if indent < current_indent {
            // Done with this level
            break;
        }
        
        // Extract value: after '='
        // We verified all lines start with '=' (after trim) in parse_ccl_string_as_list
        // But here we rely on find('=').
        let eq_pos = line.find('=').unwrap_or(0); 
        // If unwrap_or(0) triggers it might be weird if line doesn't have '=', 
        // but we filtered lines earlier.
        
        let val_str = line[eq_pos+1..].trim().to_string();
        
        *index += 1;
        
        // Check for children (next lines with MORE indent)
        let mut children = Vec::new();
        if *index < lines.len() {
            let next_line_idx = *index;
            let next_line = lines[next_line_idx];
            let mut next_indent = 0;
            for c in next_line.chars() {
                if c.is_whitespace() { next_indent += 1; } else { break; }
            }
            
            // Note: fixup only applies to line 0. Line 1+ have specific indent.
            
            if next_indent > indent {
                children = parse_lines(lines, next_indent, index, None);
            }
        }
        
        items.push(Item { value: val_str, children });
    }
    items
}

fn item_to_value(item: Item, span: Span) -> Value {
    if item.children.is_empty() {
         Value::string(item.value, span)
    } else {
         // It has children, so the 'value' becomes a key.
         // { "value": [children...] }
         let children_vals: Vec<Value> = item.children.into_iter().map(|c| item_to_value(c, span)).collect();
         Value::record(record! {
             item.value => Value::list(children_vals, span),
         }, span)
    }
}
