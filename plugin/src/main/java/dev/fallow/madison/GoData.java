package dev.fallow.madison;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;

final class GoData {
    static List<Atlas.Place> readPlaces(Path file) throws IOException {
        var lines = Files.readAllLines(file);
        if (lines.isEmpty() || !lines.getFirst().equals("name\taddress\tx\ty\tz\tyaw\tpitch")) {
            throw new IOException("Invalid header in " + file);
        }
        var places = new ArrayList<Atlas.Place>();
        for (int i = 1; i < lines.size(); i++) {
            // The search export omits the book category and uses the hint column for the address.
            var place = Atlas.Place.parse("\t" + lines.get(i));
            if ((place.name().isBlank() && place.hint().isBlank())
                    || Math.abs(place.x()) > 2048 || Math.abs(place.z()) > 2048
                    || place.y() < 1 || place.y() >= 192
                    || !Float.isFinite(place.yaw()) || !(Math.abs(place.pitch()) <= 90)) {
                throw new IOException("Invalid destination in " + file + " at line " + (i + 1));
            }
            places.add(place);
        }
        return places;
    }

    static Map<String,String> nicknames(List<String> lines, List<Atlas.Place> book,
                                        java.util.function.Consumer<String> warn) {
        var aliases = new LinkedHashMap<String,String>();
        for (String line : lines) {
            if (line.isBlank() || line.stripLeading().startsWith("#")) continue;
            String[] fields = line.strip().split("\t+");
            if (fields.length != 2 || book.stream().noneMatch(p -> p.name().equals(fields[1].strip()))) {
                warn.accept("Skipping invalid nickname in nicknames.tsv: " + line);
                continue;
            }
            aliases.put(fields[0].strip(), fields[1].strip());
        }
        return aliases;
    }
}
