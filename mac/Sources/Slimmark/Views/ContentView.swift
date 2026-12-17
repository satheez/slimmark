import SlimmarkKit
import SwiftUI
import UniformTypeIdentifiers

/// The one window: the list on the left, the comparison in the middle, settings on the right.
struct ContentView: View {
    @EnvironmentObject var model: AppModel
    @State private var dropping = false

    var body: some View {
        ZStack(alignment: .bottom) {
            AmbientBackground()
            HStack(spacing: 14) {
                if model.items.isEmpty {
                    DropZone(highlight: dropping)
                } else {
                    QueueView().frame(width: 300)
                    VStack(spacing: 14) {
                        CompareView()
                        BottomBar()
                    }
                }
                if model.showSettings {
                    SettingsPanel()
                        .frame(width: 330)
                        .transition(.move(edge: .trailing).combined(with: .opacity))
                }
            }
            .padding(14)
            if let banner = model.banner {
                BannerView(banner: banner)
                    .padding(.bottom, model.items.isEmpty ? 24 : 96)
                    .transition(.move(edge: .bottom).combined(with: .opacity))
            }
        }
        .animation(.snappy(duration: 0.25), value: model.showSettings)
        .animation(.snappy(duration: 0.25), value: model.banner)
        .onDrop(of: [.fileURL, .image], isTargeted: $dropping) { providers in
            model.load(providers)
            return true
        }
        .onPasteCommand(of: [.fileURL, .png, .tiff, .jpeg, .image]) { providers in model.load(providers) }
        .task {
            if let folder = ScreenshotTour.folder { await ScreenshotTour.run(into: folder) }
        }
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button { model.chooseFiles() } label: { Label(model.t("toolbar.add"), systemImage: "plus") }
                    .help(model.t("toolbar.add"))
                Button { model.clear() } label: { Label(model.t("toolbar.clear"), systemImage: "trash") }
                    .help(model.t("toolbar.clear"))
                    .disabled(model.items.isEmpty)
                Button { model.showSettings.toggle() } label: { Label(model.t("toolbar.settings"), systemImage: "sidebar.right") }
                    .help(model.t("toolbar.settings"))
            }
        }
        .alert(model.t("replace.title"), isPresented: $model.confirmReplace) {
            Button(model.t("replace.confirm"), role: .destructive) { model.replaceOriginals() }
            Button(model.t("cancel"), role: .cancel) {}
        } message: {
            Text(model.t("replace.body", ["count": "\(model.finished.count)", "trash": "Trash"]))
        }
    }
}

/// Shown before any image is added.
struct DropZone: View {
    @EnvironmentObject var model: AppModel
    var highlight: Bool

    var body: some View {
        VStack(spacing: 14) {
            Image(systemName: "photo.stack")
                .font(.system(size: 54, weight: .light))
                .foregroundStyle(Brand.gradient)
            Text(model.t("drop.title")).font(.title2.weight(.semibold))
            Text(model.t("drop.subtitle")).foregroundStyle(.secondary)
            Button(model.t("drop.choose")) { model.chooseFiles() }
                .buttonStyle(GradientButtonStyle())
                .padding(.top, 6)
            VStack(spacing: 4) {
                Text(model.t("drop.formats"))
                Label(model.t("drop.private"), systemImage: "lock.fill")
            }
            .font(.caption)
            .foregroundStyle(.secondary)
            .padding(.top, 10)
        }
        .multilineTextAlignment(.center)
        .padding(40)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(RoundedRectangle(cornerRadius: 22, style: .continuous)
            .fill(highlight ? Brand.pink.opacity(0.08) : Color.primary.opacity(0.03)))
        .overlay(RoundedRectangle(cornerRadius: 22, style: .continuous)
            .strokeBorder(highlight ? Brand.pink : Color.primary.opacity(0.18), style: StrokeStyle(lineWidth: 2, dash: [8, 6])))
        .contentShape(Rectangle())
        .onTapGesture { model.chooseFiles() }
    }
}

/// A note after saving, with a button to show the files.
struct BannerView: View {
    @EnvironmentObject var model: AppModel
    let banner: Banner

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: banner.isError ? "exclamationmark.triangle.fill" : "checkmark.circle.fill")
                .foregroundStyle(banner.isError ? Color.orange : Brand.pink)
            Text(banner.text).lineLimit(3).fixedSize(horizontal: false, vertical: true)
            if !banner.reveal.isEmpty {
                Button(model.t("save.show", ["fileManager": "Finder"])) {
                    NSWorkspace.shared.activateFileViewerSelecting(banner.reveal)
                }
                .buttonStyle(SoftButtonStyle(height: 30))
            }
            Button { model.banner = nil } label: { Label(model.t("ok"), systemImage: "xmark") }
                .buttonStyle(IconButtonStyle())
        }
        .font(.callout)
        .card(padding: 12, radius: 14)
        .frame(maxWidth: 640)
    }
}
