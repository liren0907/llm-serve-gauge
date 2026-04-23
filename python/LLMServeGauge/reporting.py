import csv
import os

from .types import BenchmarkMetrics

try:
    import matplotlib.pyplot as plt

    MATPLOTLIB_AVAILABLE = True
except ImportError:
    MATPLOTLIB_AVAILABLE = False


class BenchmarkReporter:
    """Handles reporting tasks: CSV export and plot generation."""

    @staticmethod
    def save_to_csv(
        results: list[BenchmarkMetrics], filename: str = "benchmark_results.csv"
    ) -> None:
        if not results:
            print("No results to save.")
            return

        fieldnames = BenchmarkMetrics.CSV_COLUMNS

        with open(filename, "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=fieldnames)
            writer.writeheader()
            for row in results:
                writer.writerow(row.to_csv_dict())

        print(f"Results saved to {filename}")

    @staticmethod
    def plot_concurrency_sweep(
        csv_filename: str = "benchmark_results.csv",
        output_filename: str = "benchmark_plot.png",
        should_plot: bool = True,
    ) -> None:
        if not should_plot:
            return

        if not MATPLOTLIB_AVAILABLE:
            print("Skipping plot generation (matplotlib not installed).")
            return

        if not os.path.exists(csv_filename):
            print(f"Error: {csv_filename} not found.")
            return

        concurrencies = []
        tps_list = []
        p50_list = []
        p99_list = []

        try:
            with open(csv_filename, "r") as f:
                reader = csv.DictReader(f)
                for row in reader:
                    if "Concurrency" in row:
                        concurrencies.append(int(row["Concurrency"]))
                        tps_list.append(float(row.get("TPS", 0)))
                        p50_list.append(float(row.get("Latency_P50", 0)))
                        p99_list.append(float(row.get("Latency_P99", 0)))
        except Exception as e:
            print(f"Error reading CSV for plotting: {e}")
            return

        if not concurrencies:
            print("No valid data found to plot.")
            return

        fig, ax1 = plt.subplots(figsize=(10, 6))

        color = "tab:blue"
        ax1.set_xlabel("Concurrency Level")
        ax1.set_ylabel("Throughput (Tokens/sec)", color=color)
        ax1.plot(concurrencies, tps_list, marker="o", color=color, label="Throughput (TPS)")
        ax1.tick_params(axis="y", labelcolor=color)
        ax1.grid(True, linestyle="--", alpha=0.7)

        ax2 = ax1.twinx()
        color = "tab:red"
        ax2.set_ylabel("Latency (seconds)", color=color)
        ax2.plot(
            concurrencies, p50_list, marker="s", linestyle="--", color="tab:orange", label="P50 Latency"
        )
        ax2.plot(concurrencies, p99_list, marker="^", linestyle="-", color=color, label="P99 Latency")
        ax2.tick_params(axis="y", labelcolor=color)

        lines1, labels1 = ax1.get_legend_handles_labels()
        lines2, labels2 = ax2.get_legend_handles_labels()
        ax1.legend(lines1 + lines2, labels1 + labels2, loc="upper left")

        plt.title("Benchmark: Throughput & Latency vs Concurrency")
        fig.tight_layout()

        print(f"Saving plot to {output_filename}...")
        plt.savefig(output_filename)
        print("Done.")
