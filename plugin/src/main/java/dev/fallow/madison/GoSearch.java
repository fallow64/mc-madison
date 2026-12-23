package dev.fallow.madison;

import java.text.Normalizer;
import java.util.*;
import java.util.regex.Pattern;

final class GoSearch {
    record Result(List<Atlas.Place> matches, boolean fuzzy) {}
    private record Entry(String label, String key, Atlas.Place place) {}

    private final List<Entry> entries = new ArrayList<>();
    private final Map<String, List<Atlas.Place>> exact = new HashMap<>();

    GoSearch(List<Atlas.Place> curated, List<Atlas.Place> generated, Map<String, String> aliases) {
        var landmarks = new HashMap<String, Atlas.Place>();
        for (var place : curated) {
            landmarks.put(place.name(), place);
            add(place.name(), key(place.name()), place);
        }
        aliases.forEach((alias, target) -> {
            var place = landmarks.get(target);
            if (place != null) add(alias, key(alias), place);
        });
        // Retain the book's chosen viewpoint when the survey names the same landmark.
        var reserved = Set.copyOf(exact.keySet());
        var addresses = new HashSet<String>();
        record Business(String name, String address) {}
        var businesses = new HashSet<Business>();
        for (var place : generated) {
            String name = key(place.name()), address = key(place.hint());
            // Several businesses may share one entrance. Keep their names
            // searchable independently, but offer the address only once.
            if (!address.isEmpty() && addresses.add(address)) add(place.hint(), address, place);
            if (!name.isEmpty() && !reserved.contains(name)
                    && (address.isEmpty() || businesses.add(new Business(name, address)))) {
                add(place.name(), name, place);
            }
        }
    }

    private void add(String label, String key, Atlas.Place place) {
        if (key.isEmpty()) return;
        var places = exact.computeIfAbsent(key, k -> new ArrayList<>());
        if (places.contains(place)) return;
        places.add(place);
        entries.add(new Entry(label, key, place));
    }

    private static final Pattern MARKS = Pattern.compile("[\\p{M}'’‘.]");
    private static final Pattern BREAKS = Pattern.compile("[^\\p{L}\\p{N}]+");

    private static String clean(String text) {
        String folded = Normalizer.normalize(text, Normalizer.Form.NFD).toLowerCase(Locale.ROOT);
        return BREAKS.matcher(MARKS.matcher(folded).replaceAll("")).replaceAll(" ").strip();
    }

    private static String key(String text) {
        String cleaned = clean(text);
        if (!cleaned.contains(" ")) return cleaned;
        String[] words = cleaned.split(" ");
        int last = words.length - 1;
        words[last] = switch (words[last]) {
            case "st" -> "street";
            case "ave", "av" -> "avenue";
            case "dr" -> "drive";
            case "ct" -> "court";
            case "pl" -> "place";
            case "ter", "terr" -> "terrace";
            case "ln" -> "lane";
            case "blvd" -> "boulevard";
            case "rd" -> "road";
            case "cir" -> "circle";
            case "sq" -> "square";
            default -> words[last];
        };
        if (Character.isDigit(cleaned.charAt(0))) {
            words[1] = switch (words[1]) {
                case "n" -> "north";
                case "s" -> "south";
                case "w" -> "west";
                case "e" -> "east";
                default -> words[1];
            };
        }
        return String.join(" ", words);
    }

    Result find(String query) {
        String q = key(query);
        if (q.isEmpty()) return new Result(List.of(), false);
        var hit = exact.get(q);
        if (hit != null) return new Result(List.copyOf(hit), false);

        var matches = new LinkedHashSet<Atlas.Place>();
        boolean numbered = Character.isDigit(q.charAt(0));
        String prefix = numbered && !q.contains(" ") ? q + " " : q;
        String interior = " " + q;
        for (var entry : entries) {
            if (entry.key.startsWith(prefix)) matches.add(entry.place);
        }
        if (!numbered) {
            for (var entry : entries) {
                if (entry.key.contains(interior)) matches.add(entry.place);
            }
        }
        // Never "correct" a house number or silently change a street direction.
        if (!matches.isEmpty() || q.length() < 4 || q.chars().anyMatch(Character::isDigit)) {
            return new Result(List.copyOf(matches), false);
        }
        for (var entry : entries) {
            if (oneEdit(q, entry.key)) matches.add(entry.place);
        }
        return new Result(List.copyOf(matches), !matches.isEmpty());
    }

    // One insertion, deletion, substitution or adjacent transposition.
    private static boolean oneEdit(String a, String b) {
        if (a.length() > b.length()) return oneEdit(b, a);
        int n = a.length();
        if (b.length() > n + 1) return false;
        int i = 0;
        while (i < n && a.charAt(i) == b.charAt(i)) i++;
        if (b.length() > n) return a.regionMatches(i, b, i + 1, n - i);
        return a.regionMatches(i + 1, b, i + 1, n - i - 1)
                || (i + 1 < n && a.charAt(i) == b.charAt(i + 1) && a.charAt(i + 1) == b.charAt(i)
                    && a.regionMatches(i + 2, b, i + 2, n - i - 2));
    }

    List<String> complete(String[] args) {
        if (args.length == 0) return List.of();
        int last = args.length - 1;
        String typed = String.join(" ", Arrays.copyOf(args, last)).strip();
        String prefix = typed.isEmpty() ? "" : key(typed) + " ";
        String query = prefix + clean(args[last]);
        var options = new LinkedHashSet<String>();
        for (var entry : entries) {
            if (!entry.key.startsWith(query)) continue;
            // Paper replaces only the current argument. Preserve earlier words,
            // including abbreviations like "W" in "123 W Joh".
            String[] words = entry.label.strip().split("\\s+", last + 1);
            if (words.length > last) options.add(words[last]);
            if (options.size() == 12) break;
        }
        return List.copyOf(options);
    }
}
