import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Asks a Minecraft Java server, of each of its block states, what redstone and walls read of it.
 *
 * <p>Run by {@code extract_registry.py} as a single-file source program, with the server's
 * classes on the class path. The game is reached by reflection, since an obfuscated release names
 * its classes and members as its mappings say, so the script passes each name in. It boots the
 * game's registries and asks every block state, in the order of their global ids and of an empty
 * world, and writes one line per state to the first argument's file, its three fields apart by
 * {@code ;}:
 *
 * <ul>
 *   <li>{@code 1} or {@code 0} for whether it conducts redstone power, by
 *       {@code isRedstoneConductor};
 *   <li>the faces that are sturdy, by {@code isFaceSturdy}, comma-joined;
 *   <li>the parts of a wall under it that it covers, comma-joined, tested on the bottom of its
 *       collision shape as {@code WallBlock} tests them.
 * </ul>
 *
 * <p>Arguments: the output file, then the names {@link #main} reads, in its order: a class, then
 * the member of it where one is read.
 */
public final class BlockStateProbe {
    /**
     * Each part of a wall with the {@code {x0, z0, x1, z1}} column, in sixteenths, that
     * {@code WallBlock} tests for it.
     */
    private static final Map<String, double[]> WALL_PARTS = new LinkedHashMap<>();

    static {
        WALL_PARTS.put("post", new double[] {7, 7, 9, 9});
        WALL_PARTS.put("north", new double[] {7, 0, 9, 9});
        WALL_PARTS.put("east", new double[] {7, 7, 16, 9});
        WALL_PARTS.put("south", new double[] {7, 7, 9, 16});
        WALL_PARTS.put("west", new double[] {0, 7, 9, 9});
    }

    /**
     * The side, in blocks, of the square of positions each collision shape is asked at: a few
     * plants and spikes stand off the middle of their cell by an offset their position picks.
     */
    private static final int REACH = 32;

    private final Iterator<String> names;

    private BlockStateProbe(Iterator<String> names) {
        this.names = names;
    }

    private Class<?> type() throws ClassNotFoundException {
        return Class.forName(names.next());
    }

    private Field field() throws ReflectiveOperationException {
        return type().getField(names.next());
    }

    private Method method(Class<?>... parameters) throws ReflectiveOperationException {
        return type().getMethod(names.next(), parameters);
    }

    public static void main(String[] args) throws Exception {
        Iterator<String> arguments = List.of(args).iterator();
        Path out = Path.of(arguments.next());
        BlockStateProbe game = new BlockStateProbe(arguments);
        game.method().invoke(null); // SharedConstants.tryDetectVersion
        game.method().invoke(null); // Bootstrap.bootStrap
        Iterable<?> states = (Iterable<?>) game.field().get(null); // Block.BLOCK_STATE_REGISTRY
        Object level = game.field().get(null); // EmptyBlockGetter.INSTANCE
        Class<?> getter = game.type(); // BlockGetter
        Class<?> pos = game.type(); // BlockPos
        Class<?> shape = game.type(); // VoxelShape
        Field down = game.field(); // Direction.DOWN
        Class<?> direction = down.getDeclaringClass();
        Field onlyFirst = game.field(); // BooleanOp.ONLY_FIRST
        Method conducts = game.method(getter, pos); // BlockStateBase.isRedstoneConductor
        Method sturdy = game.method(getter, pos, direction); // BlockStateBase.isFaceSturdy
        Method collision = game.method(getter, pos); // BlockStateBase.getCollisionShape
        Method face = game.method(direction); // VoxelShape.getFaceShape
        Class<?> d = double.class;
        Method box = game.method(d, d, d, d, d, d); // Shapes.box
        Method joined = // Shapes.joinIsNotEmpty
                game.method(shape, shape, onlyFirst.getDeclaringClass());
        if (arguments.hasNext()) {
            throw new IllegalArgumentException("an unread name: " + arguments.next());
        }

        Map<String, Object> parts = new LinkedHashMap<>();
        for (Map.Entry<String, double[]> part : WALL_PARTS.entrySet()) {
            double[] at = part.getValue();
            Object column =
                    box.invoke(null, at[0] / 16, 0.0, at[1] / 16, at[2] / 16, 1.0, at[3] / 16);
            parts.put(part.getKey(), column);
        }
        List<Object> places = new ArrayList<>();
        for (int x = 0; x < REACH; x++) {
            for (int z = 0; z < REACH; z++) {
                places.add(
                        pos.getConstructor(int.class, int.class, int.class).newInstance(x, 0, z));
            }
        }

        StringBuilder answers = new StringBuilder();
        for (Object state : states) {
            Object origin = places.get(0);
            answers.append((Boolean) conducts.invoke(state, level, origin) ? '1' : '0').append(';');
            List<String> whole = new ArrayList<>();
            for (Object toward : direction.getEnumConstants()) {
                if ((Boolean) sturdy.invoke(state, level, origin, toward)) {
                    whole.add(toward.toString());
                }
            }
            answers.append(String.join(",", whole)).append(';');
            // A part is covered when it is wherever the block stands.
            Set<String> covered = new LinkedHashSet<>(parts.keySet());
            Object last = null;
            for (Object place : places) {
                Object found = collision.invoke(state, level, place);
                if (found == last) {
                    continue;
                }
                last = found;
                Object bottom = face.invoke(found, down.get(null));
                for (Map.Entry<String, Object> part : parts.entrySet()) {
                    if ((Boolean)
                            joined.invoke(null, part.getValue(), bottom, onlyFirst.get(null))) {
                        covered.remove(part.getKey());
                    }
                }
            }
            answers.append(String.join(",", covered)).append('\n');
        }
        Files.writeString(out, answers);
    }
}
