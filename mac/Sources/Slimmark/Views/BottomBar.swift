import SlimmarkKit
import SwiftUI

/// Totals for the whole list, and the buttons that save it.
struct BottomBar: View {
    @EnvironmentObject var model: AppModel

    var body: some View {
        let totals = model.totals
        let busy = model.workingCount
        HStack(spacing: 12) {
            if busy > 0 {
                VStack(alignment: .leading, spacing: 6) {
                    Text(model.t("bottom.working", ["done": "\(model.items.count - busy)", "count": "\(model.items.count)"]))
                        .font(.callout).monospacedDigit()
                    GradientProgress(fraction: Double(model.items.count - busy) / Double(max(model.items.count, 1)))
                        .frame(width: 220)
                }
            } else {
                VStack(alignment: .leading, spacing: 2) {
                    Text(model.t("bottom.total", ["count": "\(totals.count)",
                                                  "original": Formatting.bytes(totals.original),
                                                  "output": Formatting.bytes(totals.output)]))
                        .font(.system(size: 13, weight: .semibold)).monospacedDigit()
                    Text(model.t("bottom.saved", ["percent": Formatting.saved(original: totals.original, output: totals.output)]))
                        .font(.caption).foregroundStyle(Brand.pink)
                }
            }
            Spacer()
            Menu {
                Button(model.t("bottom.replace")) { model.confirmReplace = true }
                    .disabled(model.finished.isEmpty)
            } label: {
                Image(systemName: "ellipsis")
            }
            .menuStyle(.borderlessButton)
            .menuIndicator(.hidden)
            .fixedSize()
            Button(model.t("bottom.saveZip")) { model.saveZip() }
                .buttonStyle(SoftButtonStyle())
                .disabled(model.finished.isEmpty)
            Button(model.t("bottom.saveAll")) { model.saveAll() }
                .buttonStyle(GradientButtonStyle())
                .disabled(model.finished.isEmpty)
        }
        .card(padding: 14)
    }
}
