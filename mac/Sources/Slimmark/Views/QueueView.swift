import SlimmarkKit
import SwiftUI

/// The list of images, each with its sizes and how much smaller it got.
struct QueueView: View {
    @EnvironmentObject var model: AppModel

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                FieldTitle(text: model.t("queue.title"))
                Spacer()
                Text(model.items.count == 1 ? model.t("queue.countOne") : model.t("queue.count", ["count": "\(model.items.count)"]))
                    .font(.caption).foregroundStyle(.secondary)
            }
            .padding(.horizontal, 14)
            .padding(.top, 12)
            List(selection: $model.selection) {
                ForEach(model.items) { item in
                    QueueRow(item: item)
                        .tag(item.id)
                        .contextMenu { menu(item) }
                }
            }
            .listStyle(.sidebar)
            .scrollContentBackground(.hidden)
            .onDeleteCommand { if let s = model.selection { model.remove([s]) } }
        }
        .card(padding: 0)
    }

    @ViewBuilder
    func menu(_ item: ImageItem) -> some View {
        Button(model.t("queue.save")) { model.saveOne(item) }.disabled(!item.isFinished)
        Button(model.t("queue.copy")) { model.copy(item) }.disabled(!item.isFinished)
        Button(model.t("queue.reveal", ["fileManager": "Finder"])) {
            NSWorkspace.shared.activateFileViewerSelecting([item.url])
        }
        Divider()
        Button(model.t("queue.remove")) { model.remove([item.id]) }
    }
}

struct QueueRow: View {
    @EnvironmentObject var model: AppModel
    @ObservedObject var item: ImageItem
    @State private var thumb: CGImage?

    var body: some View {
        HStack(spacing: 10) {
            ZStack {
                RoundedRectangle(cornerRadius: 7).fill(Color.primary.opacity(0.06))
                if let thumb {
                    Image(decorative: thumb, scale: 2).resizable().scaledToFill()
                } else {
                    Image(systemName: "photo").foregroundStyle(.secondary)
                }
            }
            .frame(width: 42, height: 42)
            .clipShape(RoundedRectangle(cornerRadius: 7))

            VStack(alignment: .leading, spacing: 3) {
                Text(item.name).lineLimit(1).truncationMode(.middle).font(.system(size: 13, weight: .medium))
                detail.font(.caption).foregroundStyle(.secondary).lineLimit(1)
            }
            Spacer(minLength: 4)
            badge
        }
        .padding(.vertical, 3)
        .help(item.errorText ?? item.url.path)
        .task(id: item.url) {
            let url = item.url
            thumb = await Task.detached(priority: .utility) { Thumbnails.make(url, maxPixels: 120) }.value
        }
    }

    @ViewBuilder var detail: some View {
        switch item.status {
        case .waiting: Text(model.t("status.waiting"))
        case .working: Text(model.t("status.working"))
        case .error: Text(item.errorText ?? model.t("status.error"))
        case .kept: Text(model.t("status.kept"))
        case .done:
            Text(model.t("stats.size", ["original": Formatting.bytes(item.result?.originalBytes ?? item.bytes),
                                         "output": Formatting.bytes(item.result?.outputBytes ?? 0)]))
        }
    }

    @ViewBuilder var badge: some View {
        switch item.status {
        case .working, .waiting:
            ProgressView().controlSize(.small).opacity(item.status == .working ? 1 : 0.35)
        case .error:
            Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
        case .kept:
            Image(systemName: "equal.circle.fill").foregroundStyle(.secondary)
        case .done:
            let o = item.result?.originalBytes ?? item.bytes, n = item.result?.outputBytes ?? 0
            Pill(text: Formatting.percent(original: o, output: n), tint: n < o ? Brand.pink : .secondary)
                .monospacedDigit()
        }
    }
}
