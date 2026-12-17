import SlimmarkKit
import SwiftUI

/// The original and the compressed image: a slider between them, side by side, or flipping.
struct CompareView: View {
    @EnvironmentObject var model: AppModel

    var body: some View {
        Group {
            if let item = model.selectedItem {
                CompareContent(item: item).id(item.id)
            } else {
                Text(model.t("compare.pick"))
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .card(padding: 0)
    }
}

struct CompareContent: View {
    @EnvironmentObject var model: AppModel
    @ObservedObject var item: ImageItem
    @Environment(\.displayScale) private var displayScale
    @State private var original: NSImage?
    @State private var compressed: NSImage?
    @State private var split: CGFloat = 0.5
    @State private var actualSize = false
    @State private var holdingOriginal = false
    @FocusState private var focused: Bool

    private var mode: Binding<String> {
        Binding(get: { model.prefs.compare }, set: { model.prefs.compare = $0 })
    }

    var body: some View {
        VStack(spacing: 0) {
            header
            Divider().opacity(0.5)
            stage
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .clipped()
            Divider().opacity(0.5)
            footer
        }
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onKeyPress(.space, phases: [.down, .up]) { press in
            holdingOriginal = press.phase == .down
            return .handled
        }
        .onAppear { focused = true }
        .task(id: item.url) { original = NSImage(contentsOf: item.url) }
        .task(id: item.output) { compressed = item.output.flatMap { NSImage(contentsOf: $0) } }
    }

    // MARK: Header and footer

    var header: some View {
        HStack(spacing: 10) {
            PillPicker(options: [
                PillOption(value: "split", title: model.t("compare.split"), icon: "rectangle.split.2x1"),
                PillOption(value: "side", title: model.t("compare.sideBySide"), icon: "square.split.2x1"),
                PillOption(value: "flip", title: model.t("compare.flip"), icon: "arrow.left.arrow.right"),
            ], selection: mode)
            Spacer()
            PillPicker(options: [
                PillOption(value: false, title: model.t("compare.fit"), icon: "arrow.down.right.and.arrow.up.left"),
                PillOption(value: true, title: model.t("compare.actual"), icon: "1.magnifyingglass"),
            ], selection: $actualSize)
        }
        .padding(10)
    }

    var footer: some View {
        HStack(spacing: 14) {
            if let r = item.result, item.isFinished {
                let o = r.originalBytes ?? item.bytes, n = r.outputBytes ?? 0
                Text(model.t("stats.size", ["original": Formatting.bytes(o), "output": Formatting.bytes(n)]))
                    .font(.system(size: 13, weight: .semibold)).monospacedDigit()
                Pill(text: Formatting.percent(original: o, output: n), tint: n < o ? Brand.pink : .secondary)
                if let w = r.width, let h = r.height {
                    Text(model.t("stats.dimensions", ["width": "\(w)", "height": "\(h)"])).foregroundStyle(.secondary)
                }
                if let q = r.quality, !(r.keptOriginal ?? false) {
                    Text(model.t("stats.quality", ["value": "\(q)"])).foregroundStyle(.secondary)
                }
                if let label = r.scoreLabel {
                    Text(model.t("stats.score", ["label": model.t("score.\(label)")]))
                        .foregroundStyle(label == "visible" ? Color.orange : .secondary)
                }
                Spacer()
                let notes = model.warnings(r)
                if !notes.isEmpty {
                    Image(systemName: "info.circle").foregroundStyle(.orange).help(notes.joined(separator: "\n"))
                }
            } else if item.status == .error {
                Label(item.errorText ?? model.t("status.error"), systemImage: "exclamationmark.triangle.fill")
                    .foregroundStyle(.orange)
                Spacer()
            } else {
                ProgressView().controlSize(.small)
                Text(model.t("compare.working")).foregroundStyle(.secondary)
                Spacer()
            }
        }
        .font(.callout)
        .lineLimit(1)
        .padding(.horizontal, 14)
        .frame(height: 44)
    }

    // MARK: The pictures

    /// The size both pictures are drawn at for 100%: one image pixel per screen pixel.
    var pixelSize: CGSize {
        let w = item.result?.width ?? item.result?.originalWidth ?? Int(original?.size.width ?? 800)
        let h = item.result?.height ?? item.result?.originalHeight ?? Int(original?.size.height ?? 600)
        return CGSize(width: CGFloat(w) / displayScale, height: CGFloat(h) / displayScale)
    }

    func picture(_ image: NSImage?) -> some View {
        Group {
            if let image {
                Image(nsImage: image)
                    .resizable()
                    .interpolation(actualSize ? .none : .high)
                    .aspectRatio(contentMode: .fit)
            } else {
                Color.clear
            }
        }
    }

    @ViewBuilder var stage: some View {
        if original == nil, compressed == nil {
            VStack(spacing: 10) {
                if item.status == .working || item.status == .waiting { ProgressView() }
                if item.isFinished || item.status == .error {
                    Text(model.t("compare.noPreview", ["format": (item.result?.originalFormat ?? item.url.pathExtension).uppercased()]))
                        .multilineTextAlignment(.center).foregroundStyle(.secondary).padding()
                }
            }
        } else if mode.wrappedValue == "side" {
            HStack(spacing: 1) {
                pane(original, label: model.t("compare.original"))
                pane(compressed ?? original, label: model.t("compare.compressed"), dim: compressed == nil)
            }
        } else if mode.wrappedValue == "flip" {
            let showOriginal = holdingOriginal || compressed == nil
            pane(showOriginal ? original : compressed,
                 label: showOriginal ? model.t("compare.original") : model.t("compare.compressed"),
                 hint: model.t("compare.flipHint"))
                .onLongPressGesture(minimumDuration: 0.01, pressing: { holdingOriginal = $0 }, perform: {})
        } else {
            zoomable { size in splitView(size) }
        }
    }

    func pane(_ image: NSImage?, label: String, dim: Bool = false, hint: String? = nil) -> some View {
        zoomable { _ in picture(image).opacity(dim ? 0.45 : 1) }
            .overlay(alignment: .topLeading) { tag(label).padding(10) }
            .overlay(alignment: .bottom) {
                if let hint { tag(hint).padding(10) }
            }
    }

    /// Fits the content in the space, or shows it at 100% in a scroll view.
    @ViewBuilder
    func zoomable<Content: View>(@ViewBuilder _ content: @escaping (CGSize) -> Content) -> some View {
        if actualSize {
            ScrollView([.horizontal, .vertical]) {
                content(pixelSize).frame(width: pixelSize.width, height: pixelSize.height)
            }
        } else {
            GeometryReader { geo in
                content(geo.size).frame(width: geo.size.width, height: geo.size.height)
            }
            .padding(12)
        }
    }

    func splitView(_ size: CGSize) -> some View {
        ZStack {
            picture(compressed ?? original).opacity(compressed == nil ? 0.45 : 1)
            picture(original)
                .mask(alignment: .leading) { Rectangle().frame(width: size.width * split) }
            Rectangle()
                .fill(.white)
                .frame(width: 2)
                .shadow(color: .black.opacity(0.4), radius: 2)
                .overlay(
                    Circle().fill(.white).frame(width: 26, height: 26)
                        .overlay(Image(systemName: "arrow.left.and.right").font(.system(size: 11, weight: .bold)).foregroundStyle(.black.opacity(0.7)))
                        .shadow(color: .black.opacity(0.3), radius: 3)
                )
                .position(x: size.width * split, y: size.height / 2)
        }
        .frame(width: size.width, height: size.height)
        .overlay(alignment: .topLeading) { tag(model.t("compare.original")).padding(10) }
        .overlay(alignment: .topTrailing) { tag(model.t("compare.compressed")).padding(10) }
        .contentShape(Rectangle())
        .gesture(DragGesture(minimumDistance: 0).onChanged { value in
            split = min(max(value.location.x / max(size.width, 1), 0), 1)
        })
    }

    func tag(_ text: String) -> some View {
        Text(text)
            .font(.caption.weight(.semibold))
            .padding(.horizontal, 8).padding(.vertical, 4)
            .background(Capsule().fill(.black.opacity(0.55)))
            .foregroundStyle(.white)
    }
}
