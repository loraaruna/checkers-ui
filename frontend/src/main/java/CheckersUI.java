import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import javafx.application.Application;
import javafx.application.Platform;
import javafx.geometry.Pos;
import javafx.scene.Scene;
import javafx.scene.control.Alert;
import javafx.scene.control.Button;
import javafx.scene.layout.GridPane;
import javafx.scene.paint.Color;
import javafx.scene.shape.Circle;
import javafx.stage.Stage;

public class CheckersUI extends Application {

    private static final int SIZE = 8;
    private static final int TILE_SIZE = 80;
    private static final String BASE_URL = "http://127.0.0.1:3000";

    private final Button[][] boardButtons = new Button[SIZE][SIZE];
    private int selectedRow = -1;
    private int selectedCol = -1;

    private final HttpClient client = HttpClient.newHttpClient();
    private final ExecutorService ioPool = Executors.newSingleThreadExecutor();
    private final ObjectMapper objectMapper = new ObjectMapper();

    @Override
    public void start(Stage primaryStage) {
        GridPane board = new GridPane();
        board.setAlignment(Pos.CENTER);

        for (int row = 0; row < SIZE; row++) {
            for (int col = 0; col < SIZE; col++) {
                Button btn = new Button();
                btn.setMinSize(TILE_SIZE, TILE_SIZE);
                btn.setPrefSize(TILE_SIZE, TILE_SIZE);

                // Checkerboard background
                boolean dark = (row + col) % 2 != 0;
                btn.setStyle(
                    "-fx-background-color: " +
                    (dark ? "#8B5A2B;" : "#F5DEB3;") +
                    "-fx-padding: 0; -fx-background-insets: 0;"
                );

                final int r = row;
                final int c = col;
                btn.setOnAction(e -> onSquareClicked(r, c));

                boardButtons[row][col] = btn;
                board.add(btn, col, row);
            }
        }

        Scene scene = new Scene(board, SIZE * TILE_SIZE, SIZE * TILE_SIZE);
        primaryStage.setTitle("Checkers");
        primaryStage.setScene(scene);
        primaryStage.show();

        // Initial render
        refreshBoard();
    }

    private void onSquareClicked(int row, int col) {
        if (selectedRow == -1) {
            selectedRow = row;
            selectedCol = col;
            highlightSelected(true);
        } else {
            String moveJson = String.format(
                "{\"from\":[%d,%d],\"to\":[%d,%d]}",
                selectedRow,
                selectedCol,
                row,
                col
            );

            final int fromR = selectedRow,
                fromC = selectedCol;
            resetSelection();

            ioPool.submit(() -> {
                try {
                    String response = sendMove(moveJson);
                    JsonNode moveResult = objectMapper.readTree(response);
                    boolean success = moveResult.get("success").asBoolean();
                    String message = moveResult.get("message").asText();

                    if (success) {
                        Platform.runLater(this::refreshBoard);
                    } else {
                        showError("Move failed: " + message);
                    }
                } catch (Exception ex) {
                    showError(
                        "Move failed: " +
                        ex.getMessage() +
                        " (from " +
                        fromR +
                        "," +
                        fromC +
                        " to " +
                        row +
                        "," +
                        col +
                        ")"
                    );
                }
            });
        }
    }

    private void highlightSelected(boolean on) {
        if (selectedRow < 0 || selectedCol < 0) return;
        Button btn = boardButtons[selectedRow][selectedCol];
        if (btn == null) return;

        boolean dark = (selectedRow + selectedCol) % 2 != 0;
        String base = dark ? "#8B5A2B" : "#F5DEB3";

        if (on) {
            btn.setStyle(
                "-fx-background-color: " +
                base +
                "; -fx-border-color: #00BFFF; -fx-border-width: 3;"
            );
        } else {
            btn.setStyle("-fx-background-color: " + base + ";");
        }
    }

    private void resetSelection() {
        highlightSelected(false);
        selectedRow = -1;
        selectedCol = -1;
    }

    private void refreshBoard() {
        ioPool.submit(() -> {
            try {
                String json = fetchState();
                JsonNode gameState = objectMapper.readTree(json);
                JsonNode boardNode = gameState.get("board");

                Platform.runLater(() -> {
                    for (int row = 0; row < SIZE; row++) {
                        JsonNode rowNode = boardNode.get(row);
                        for (int col = 0; col < SIZE; col++) {
                            Button btn = boardButtons[row][col];
                            btn.setGraphic(null); // clear piece

                            int piece = rowNode.get(col).asInt();
                            if (piece != 0) {
                                Circle circle = new Circle(TILE_SIZE / 3.0);
                                switch (piece) {
                                    case 1:
                                        circle.setFill(Color.BLACK); // Black man
                                        break;
                                    case 2:
                                        circle.setFill(Color.RED); // Red man
                                        break;
                                    case 3:
                                        circle.setFill(Color.DARKGRAY); // Black king
                                        circle.setStroke(Color.GOLD);
                                        circle.setStrokeWidth(2);
                                        break;
                                    case 4:
                                        circle.setFill(Color.DARKRED); // Red king
                                        circle.setStroke(Color.GOLD);
                                        circle.setStrokeWidth(2);
                                        break;
                                }
                                btn.setGraphic(circle);
                            }
                        }
                    }
                });
            } catch (Exception e) {
                showError("Failed to fetch state: " + e.getMessage());
            }
        });
    }

    private String fetchState() throws Exception {
        HttpRequest req = HttpRequest.newBuilder()
            .uri(new URI(BASE_URL + "/state"))
            .GET()
            .build();

        HttpResponse<String> res = client.send(
            req,
            HttpResponse.BodyHandlers.ofString()
        );
        return res.body();
    }

    private String sendMove(String json) throws Exception {
        HttpRequest req = HttpRequest.newBuilder()
            .uri(new URI(BASE_URL + "/move"))
            .header("Content-Type", "application/json")
            .POST(HttpRequest.BodyPublishers.ofString(json))
            .build();

        HttpResponse<String> res = client.send(
            req,
            HttpResponse.BodyHandlers.ofString()
        );
        return res.body();
    }

    private void showError(String msg) {
        Platform.runLater(() -> {
            Alert alert = new Alert(Alert.AlertType.ERROR);
            alert.setHeaderText("Checkers UI Error");
            alert.setContentText(msg);
            alert.showAndWait();
        });
    }

    @Override
    public void stop() {
        ioPool.shutdownNow();
    }

    public static void main(String[] args) {
        launch(args);
    }
}
