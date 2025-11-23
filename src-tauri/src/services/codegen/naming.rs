// Naming utilities for converting between different naming conventions

/// Convert to PascalCase
/// Handles both snake_case (with underscores) and camelCase (with uppercase word boundaries)
pub fn to_pascal_case(s: &str) -> String {
    // If it contains underscores, split on them
    if s.contains('_') {
        return s
            .split('_')
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => {
                        first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                    }
                }
            })
            .collect();
    }

    // Handle camelCase by detecting word boundaries (uppercase letters)
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        // Find the start of the current word (first uppercase or start of string)
        let word_start = i;

        // Find the end of the current word (next uppercase or end of string)
        let mut word_end = word_start + 1;
        while word_end < chars.len() && chars[word_end].is_lowercase() {
            word_end += 1;
        }

        // Extract the word
        let word: String = chars[word_start..word_end].iter().collect();

        // Capitalize first letter and lowercase the rest
        let mut word_chars = word.chars();
        if let Some(first) = word_chars.next() {
            result.push(first.to_uppercase().next().unwrap_or(first));
            result.push_str(&word_chars.as_str().to_lowercase());
        }

        i = word_end;
    }

    result
}

/// Convert to camelCase
pub fn to_camel_case(s: &str) -> String {
    // If already in camelCase (starts with lowercase, has uppercase letters), return as-is
    if s.chars().next().map(|c| c.is_lowercase()).unwrap_or(false)
        && s.chars().any(|c| c.is_uppercase())
        && !s.contains('_')
    {
        return s.to_string();
    }

    // Handle names with underscores
    if s.contains('_') {
        let parts: Vec<&str> = s.split('_').collect();
        let mut result = String::new();
        for (i, part) in parts.iter().enumerate() {
            if i == 0 {
                result.push_str(&part.to_lowercase());
            } else {
                let mut chars = part.chars();
                if let Some(first) = chars.next() {
                    result.push(first.to_uppercase().next().unwrap_or(first));
                    result.push_str(&chars.as_str().to_lowercase());
                }
            }
        }
        result
    } else if s.chars().all(|c| c.is_uppercase() || !c.is_alphabetic()) {
        // All uppercase (like "ID", "URL") - convert to camelCase
        s.to_lowercase()
    } else if s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
        // Starts with uppercase (PascalCase) - convert to camelCase first, then check for word boundaries
        let mut chars = s.chars();
        let camel_case = if let Some(first) = chars.next() {
            format!("{}{}", first.to_lowercase(), chars.as_str())
        } else {
            s.to_string()
        };
        // Recursively call to_camel_case on the camelCase version to detect word boundaries
        // But avoid infinite recursion by checking if it's already camelCase
        if camel_case == s.to_lowercase() {
            // Already processed, continue with word boundary detection
            s.to_string()
        } else {
            // Recursively process to detect word boundaries in the camelCase version
            to_camel_case(&camel_case)
        }
    } else {
        // Handle camelCase conversion for names without underscores
        // First, check if it's a simple valid word (all lowercase, no compound words)
        // If so, return as-is to avoid incorrect splitting
        let lower = s.to_lowercase();
        if lower == s && !lower.contains(|c: char| c.is_uppercase()) {
            // Check if any word boundaries would incorrectly split this word
            let word_boundaries_check = vec![
                "authorization",
                "configuration",
                "customization",
                "notification",
                "registration",
                "utilization",
                "validation",
                "container",
                "background",
                "overview",
                "response",
                "settings",
                "provider",
                "partner",
                "permission",
                "operator",
                "device",
                "config",
                "status",
                "remote",
                "access",
                "backup",
                "network",
                "session",
                "mutation",
                "query",
                "header",
                "banner",
                "gradient",
                "graph",
                "array",
                "parity",
                "check",
                "flash",
                "mini",
                "meta",
                "color",
                "clone",
            ];

            // If the word doesn't contain any of these as substrings (except at word boundaries),
            // return as-is
            let mut would_split = false;
            for word in &word_boundaries_check {
                if lower.contains(word) && !lower.starts_with(word) && !lower.ends_with(word) {
                    // Check if it's a proper word boundary (not in the middle of another word)
                    if let Some(pos) = lower.find(word) {
                        // Check if it's at a word boundary (preceded by end of string or non-letter)
                        if pos > 0
                            && lower
                                .chars()
                                .nth(pos - 1)
                                .map(|c| c.is_alphabetic())
                                .unwrap_or(false)
                        {
                            continue; // Not a word boundary, skip
                        }
                        // Check if followed by end of string or non-letter
                        let end_pos = pos + word.len();
                        if end_pos < lower.len()
                            && lower
                                .chars()
                                .nth(end_pos)
                                .map(|c| c.is_alphabetic())
                                .unwrap_or(false)
                        {
                            continue; // Not a word boundary, skip
                        }
                        would_split = true;
                        break;
                    }
                }
            }

            // If it's a simple word that wouldn't be split correctly, return as-is
            if !would_split {
                return s.to_string();
            }
        }

        // Common word boundaries to detect (in order of length - longest first for proper matching)
        let word_boundaries = vec![
            "authorization",
            "configuration",
            "customization",
            "notification",
            "registration",
            "utilization",
            "validation",
            "container",
            "background",
            "overview",
            "response",
            "settings",
            "provider",
            "partner",
            "permission",
            "operator",
            "device",
            "config",
            "status",
            "remote",
            "access",
            "backup",
            "network",
            "session",
            "mutation",
            "query",
            "header",
            "banner",
            "gradient",
            "graph",
            "array",
            "parity",
            "check",
            "flash",
            "mini",
            "meta",
            "color",
            "clone",
            "by",
            "for",
            "to",
            "from",
            "with",
            "in",
            "on",
            "at",
        ];

        // Try to find word boundaries and capitalize appropriately
        let mut result = String::new();
        let mut i = 0;
        let chars: Vec<char> = s.chars().collect();

        while i < chars.len() {
            let remaining = &s[i..].to_lowercase();
            let mut found = false;

            // Try to match word boundaries (longest first)
            for word in &word_boundaries {
                if remaining.starts_with(word) {
                    // Check if this is the end of the string or if there's a next char
                    let next_char_pos = i + word.len();
                    if next_char_pos >= chars.len() {
                        // This is the end of the string - treat as a word boundary
                        if result.is_empty() {
                            // First word - keep lowercase
                            result.push_str(&word[..1]);
                            result.push_str(&word[1..]);
                        } else {
                            // Subsequent word - capitalize first letter
                            result
                                .push(word.chars().next().unwrap().to_uppercase().next().unwrap());
                            result.push_str(&word[1..]);
                        }
                        i += word.len();
                        found = true;
                        break;
                    } else if let Some(&next) = chars.get(next_char_pos) {
                        // Word boundary if next char is lowercase, numeric, OR uppercase (indicating a new word)
                        if next.is_lowercase() || next.is_numeric() || next.is_uppercase() {
                            // This is a word boundary - capitalize the first letter of the word
                            if result.is_empty() {
                                // First word - keep lowercase
                                result.push_str(&word[..1]);
                                result.push_str(&word[1..]);
                            } else {
                                // Subsequent word - capitalize first letter
                                result.push(
                                    word.chars().next().unwrap().to_uppercase().next().unwrap(),
                                );
                                result.push_str(&word[1..]);
                            }
                            i += word.len();
                            found = true;
                            break;
                        }
                    }
                }
            }

            if !found {
                // No word boundary found, just copy the character
                if result.is_empty() {
                    result.push(chars[i].to_lowercase().next().unwrap_or(chars[i]));
                } else {
                    result.push(chars[i]);
                }
                i += 1;
            }
        }

        // If we found word boundaries, return the result
        if !result.is_empty() && result != s.to_lowercase() {
            return result;
        }

        // If we didn't find any word boundaries, try common suffix patterns
        if result == s.to_lowercase() {
            let patterns = vec![
                ("ip", "Ip"),
                ("url", "Url"),
                ("id", "Id"),
                ("key", "Key"),
                ("guid", "Guid"),
            ];

            for (suffix, replacement) in patterns {
                if lower.ends_with(suffix) && lower.len() > suffix.len() {
                    let prefix = &lower[..lower.len() - suffix.len()];
                    return format!("{}{}", prefix, replacement);
                }
            }
        }

        // If no pattern matches and it's all lowercase, try to detect common word boundaries
        if lower == s && s.len() > 4 {
            // Try common two-letter endings
            if lower.ends_with("ip") && !lower.ends_with("ship") && !lower.ends_with("chip") {
                let prefix = &lower[..lower.len() - 2];
                return format!("{}{}", prefix, "Ip");
            }
            if lower.ends_with("url") {
                let prefix = &lower[..lower.len() - 3];
                return format!("{}{}", prefix, "Url");
            }
            if lower.ends_with("id") && !lower.ends_with("guid") {
                let prefix = &lower[..lower.len() - 2];
                return format!("{}{}", prefix, "Id");
            }
        }

        // Default: return as-is if already has uppercase (camelCase), otherwise lowercase
        if s.chars().any(|c| c.is_uppercase()) {
            s.to_string()
        } else {
            lower
        }
    }
}

/// Convert to snake_case
pub fn to_snake_case(s: &str) -> String {
    let camel = to_camel_case(s);
    let mut result = String::new();
    for (i, c) in camel.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_lowercase().next().unwrap_or(c));
    }
    result
}
