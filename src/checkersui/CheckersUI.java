import javafx.application.Application;
import javafx.geometry.Point2D;
import javafx.geometry.Pos;
import javafx.scene.Scene;
import javafx.scene.input.MouseEvent;
import javafx.scene.layout.BorderPane;
import javafx.scene.layout.GridPane;
import javafx.scene.layout.StackPane;
import javafx.scene.paint.Color;
import javafx.scene.shape.Circle;
import javafx.scene.shape.Rectangle;
import javafx.scene.text.Font;
import javafx.scene.text.Text;
import javafx.stage.Stage;

/**
 * Beginner-friendly Checkers UI-only frontend in JavaFX.
 * This code shows:
 * - How to create a board with tiles in JavaFX.
 * - How to place pieces on specific tiles.
 * - How to drag and drop pieces (no game rules applied).
 * - How to visually mark a piece as a king by double-clicking.
 */
public class CheckersUI extends Application {
    private static final int TILE_SIZE = 80; // Each tile's width and height in pixels
    private static final int BOARD_SIZE = 8; // Number of rows and columns

    // Store references to each tile's StackPane
    private StackPane[][] tilePanes = new StackPane[BOARD_SIZE][BOARD_SIZE];

    @Override
    public void start(Stage stage) {
        BorderPane root = new BorderPane(); // Root layout
        GridPane board = new GridPane();    // Grid layout for board tiles

        // Create the 8x8 board
        for (int r = 0; r < BOARD_SIZE; r++) {
            for (int c = 0; c < BOARD_SIZE; c++) {
                Rectangle sq = new Rectangle(TILE_SIZE, TILE_SIZE);
                boolean dark = (r + c) % 2 == 1; // Dark squares where pieces go
                sq.setFill(dark ? Color.SADDLEBROWN : Color.BEIGE);
                sq.setStroke(Color.BLACK);
                StackPane stack = new StackPane(sq);
                stack.setPrefSize(TILE_SIZE, TILE_SIZE);
                stack.setAlignment(Pos.CENTER);
                tilePanes[r][c] = stack; // Store reference for later use
                board.add(stack, c, r);  // Add tile to board
            }
        }

        // Place black pieces at the top
        for (int r = 0; r <= 2; r++) {
            for (int c = 0; c < BOARD_SIZE; c++) {
                if ((r + c) % 2 == 1) addPiece(r, c, Color.BLACK);
            }
        }
        // Place red pieces at the bottom
        for (int r = 5; r <= 7; r++) {
            for (int c = 0; c < BOARD_SIZE; c++) {
                if ((r + c) % 2 == 1) addPiece(r, c, Color.RED);
            }
        }

        root.setCenter(board);

        Scene scene = new Scene(root, TILE_SIZE * BOARD_SIZE, TILE_SIZE * BOARD_SIZE);
        stage.setTitle("Checkers — UI Only");
        stage.setScene(scene);
        stage.show();
    }

    /**
     * Adds a piece to the board at the given row and column.
     * @param row board row
     * @param col board column
     * @param color piece color (red or black)
     */
    private void addPiece(int row, int col, Color color) {
        Circle disk = new Circle(TILE_SIZE * 0.36); // Piece shape
        disk.setFill(color);
        disk.setStroke(Color.DARKGRAY);
        disk.setStrokeWidth(1.2);

        Text king = new Text("K"); // Marker for king pieces
        king.setFont(Font.font(18));
        king.setFill(Color.WHITE);
        king.setVisible(false); // Initially hidden

        StackPane holder = new StackPane(disk, king);
        holder.setPickOnBounds(false);
        tilePanes[row][col].getChildren().add(holder);

        final Point2D[] dragOffset = {null}; // To track dragging start position

        // On mouse press: prepare to drag
        holder.addEventFilter(MouseEvent.MOUSE_PRESSED, e -> {
            dragOffset[0] = new Point2D(e.getSceneX() - holder.localToScene(holder.getBoundsInLocal()).getMinX(),
                    e.getSceneY() - holder.localToScene(holder.getBoundsInLocal()).getMinY());
            holder.toFront();
            disk.setEffect(new javafx.scene.effect.DropShadow(12, Color.YELLOW)); // Highlight
            e.consume();
        });

        // While dragging: move the piece visually
        holder.addEventFilter(MouseEvent.MOUSE_DRAGGED, e -> {
            double x = e.getSceneX() - dragOffset[0].getX();
            double y = e.getSceneY() - dragOffset[0].getY();
            holder.setTranslateX(x - tilePanes[0][0].getScene().getX());
            holder.setTranslateY(y - tilePanes[0][0].getScene().getY());
            e.consume();
        });

        // On release: snap to nearest dark square
        holder.addEventFilter(MouseEvent.MOUSE_RELEASED, e -> {
            disk.setEffect(null); // Remove highlight
            Point2D scenePoint = new Point2D(e.getSceneX(), e.getSceneY());
            int nearestR = -1, nearestC = -1;
            double bestDist = Double.MAX_VALUE;
            for (int r = 0; r < BOARD_SIZE; r++) {
                for (int c = 0; c < BOARD_SIZE; c++) {
                    if ((r + c) % 2 == 0) continue; // Only dark squares
                    Point2D center = tileCenterInScene(tilePanes[r][c]);
                    double d = center.distance(scenePoint);
                    if (d < bestDist) {
                        bestDist = d;
                        nearestR = r; nearestC = c;
                    }
                }
            }
            if (nearestR >= 0) {
                StackPane oldParent = (StackPane) holder.getParent();
                if (oldParent != null) oldParent.getChildren().remove(holder);
                holder.setTranslateX(0);
                holder.setTranslateY(0);
                tilePanes[nearestR][nearestC].getChildren().add(holder);
            }
            e.consume();
        });

        // Double-click to toggle king marker (UI only)
        holder.setOnMouseClicked(e -> {
            if (e.getClickCount() == 2) king.setVisible(!king.isVisible());
        });
    }

    /**
     * Calculates the center of a tile in scene coordinates.
     */
    private Point2D tileCenterInScene(StackPane tile) {
        double x = tile.localToScene(tile.getBoundsInLocal()).getMinX() + tile.getWidth() / 2.0;
        double y = tile.localToScene(tile.getBoundsInLocal()).getMinY() + tile.getHeight() / 2.0;
        return new Point2D(x, y);
    }

    public static void main(String[] args) {
        launch(args);
    }
}
