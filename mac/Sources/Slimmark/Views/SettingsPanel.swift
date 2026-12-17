import SlimmarkKit
import SwiftUI

/// Everything that changes how images are compressed and saved. Changes apply to the whole list.
struct SettingsPanel: View {
    @EnvironmentObject var model: AppModel

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                Text(model.t("settings.title")).font(.title3.weight(.semibold))
                presets
                compression
                format
                target
                resize
                details
                advanced
                saving
                language
                about
            }
            .padding(16)
        }
        .card(padding: 0)
    }

    // MARK: Bindings

    func bind<T>(_ path: WritableKeyPath<EngineSettings, T>) -> Binding<T> {
        Binding(get: { model.settings[keyPath: path] }, set: { model.settings[keyPath: path] = $0 })
    }

    func bindPref<T>(_ path: WritableKeyPath<Prefs, T>) -> Binding<T> {
        Binding(get: { model.prefs[keyPath: path] }, set: { model.prefs[keyPath: path] = $0 })
    }

    func number(_ path: WritableKeyPath<EngineSettings, Int>) -> Binding<Double> {
        Binding(get: { Double(model.settings[keyPath: path]) },
                set: { model.settings[keyPath: path] = Int($0.rounded()) })
    }

    func section<Content: View>(_ title: String, @ViewBuilder _ content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            FieldTitle(text: title)
            content()
        }
    }

    func picker(_ selection: Binding<String>, _ options: [(String, String)]) -> some View {
        Picker("", selection: selection) {
            ForEach(options, id: \.0) { Text(model.t($0.1)).tag($0.0) }
        }
        .labelsHidden()
        .pickerStyle(.menu)
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    // MARK: Sections

    var presets: some View {
        let current = model.files.presetMatching(model.settings)
        return section(model.t("settings.preset") + (current == nil ? " · " + model.t("preset.custom") : "")) {
            LazyVGrid(columns: [GridItem(.flexible(), spacing: 8), GridItem(.flexible())], spacing: 8) {
                ForEach(model.files.presets) { p in
                    ChoiceTile(title: model.t("preset.\(p.id)"), note: nil, selected: current == p.id) {
                        model.applyPreset(p.id)
                    }
                }
            }
        }
    }

    var compression: some View {
        section(model.t("settings.mode")) {
            Picker("", selection: bind(\.mode)) {
                Text(model.t("mode.lossy")).tag("lossy")
                Text(model.t("mode.lossless")).tag("lossless")
            }
            .labelsHidden()
            .pickerStyle(.segmented)
            if !model.settings.isLossless {
                HStack {
                    Text(model.t("settings.quality"))
                    Spacer()
                    Text("\(model.settings.quality)").monospacedDigit().foregroundStyle(.secondary)
                }
                Slider(value: number(\.quality), in: 1...100, step: 1)
                    .tint(Brand.pink)
                Text(model.t("settings.qualityHelp")).font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    var format: some View {
        section(model.t("settings.format")) {
            picker(bind(\.format), [("same", "format.same"), ("jpeg", "format.jpeg"), ("png", "format.png"),
                                    ("webp", "format.webp"), ("avif", "format.avif"), ("auto", "format.auto")])
            if model.settings.format == "jpeg" || model.settings.format == "same" {
                HStack {
                    Text(model.t("settings.background")).font(.caption)
                    Spacer()
                    ColorPicker("", selection: backgroundColor, supportsOpacity: false).labelsHidden()
                }
            }
        }
    }

    var backgroundColor: Binding<Color> {
        Binding(get: { Color(hex: model.settings.background) ?? .white },
                set: { model.settings.background = $0.hex })
    }

    var targetMode: Binding<String> {
        Binding(get: {
            if model.settings.targetKb != nil { return "size" }
            if model.settings.targetReduction != nil { return "reduction" }
            return "off"
        }, set: { mode in
            model.settings.targetKb = mode == "size" ? (model.settings.targetKb ?? 200) : nil
            model.settings.targetReduction = mode == "reduction" ? (model.settings.targetReduction ?? 50) : nil
        })
    }

    var target: some View {
        section(model.t("settings.target")) {
            picker(targetMode, [("off", "target.off"), ("size", "target.size"), ("reduction", "target.reduction")])
            if model.settings.targetKb != nil {
                HStack {
                    TextField("", value: Binding(get: { model.settings.targetKb ?? 200 },
                                                 set: { model.settings.targetKb = max(1, $0) }), format: .number)
                        .textFieldStyle(.roundedBorder).frame(width: 90)
                    Text(model.t("target.kb"))
                }
            }
            if let r = model.settings.targetReduction {
                HStack {
                    Slider(value: Binding(get: { Double(r) }, set: { model.settings.targetReduction = Int($0.rounded()) }),
                           in: 10...95, step: 5).tint(Brand.pink)
                    Text("\(r)%").monospacedDigit().frame(width: 40, alignment: .trailing)
                }
            }
            if targetMode.wrappedValue != "off" {
                Text(model.t("target.help")).font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    var resize: some View {
        section(model.t("settings.resize")) {
            picker(bind(\.resize.mode), [("off", "resize.off"), ("fit", "resize.fit"), ("percent", "resize.percent")])
            if model.settings.resize.mode == "fit" {
                HStack {
                    Text(model.t("resize.width")).font(.caption)
                    TextField("", value: bind(\.resize.width), format: .number).textFieldStyle(.roundedBorder).frame(width: 70)
                    Text(model.t("resize.height")).font(.caption)
                    TextField("", value: bind(\.resize.height), format: .number).textFieldStyle(.roundedBorder).frame(width: 70)
                }
            }
            if model.settings.resize.mode == "percent" {
                HStack {
                    Slider(value: bind(\.resize.percent), in: 5...100, step: 5).tint(Brand.pink)
                    Text("\(Int(model.settings.resize.percent))%").monospacedDigit().frame(width: 40, alignment: .trailing)
                }
            }
            if model.settings.resize.mode != "off" {
                Text(model.t("resize.help")).font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    var details: some View {
        section(model.t("settings.metadata")) {
            picker(bind(\.metadata), [("remove", "metadata.remove"), ("copyright", "metadata.copyright"), ("keep", "metadata.keep")])
            Text(model.t("metadata.help")).font(.caption).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
            FieldTitle(text: model.t("settings.colorProfile")).padding(.top, 6)
            picker(bind(\.colorProfile), [("srgb", "color.srgb"), ("keep", "color.keep")])
            Toggle(model.t("settings.keepOriginal"), isOn: bind(\.keepOriginalIfLarger))
        }
    }

    var advanced: some View {
        DisclosureGroup(model.t("settings.advanced")) {
            VStack(alignment: .leading, spacing: 10) {
                FieldTitle(text: model.t("jpeg.title"))
                Toggle(model.t("jpeg.progressive"), isOn: bind(\.jpeg.progressive))
                HStack {
                    Text(model.t("jpeg.chroma")).font(.caption)
                    picker(bind(\.jpeg.chroma), [("420", "chroma.420"), ("422", "chroma.422"), ("444", "chroma.444")])
                }
                FieldTitle(text: model.t("png.title")).padding(.top, 4)
                HStack {
                    Text(model.t("png.colors")).font(.caption)
                    Picker("", selection: bind(\.png.maxColors)) {
                        Text(model.t("png.colorsAuto")).tag(0)
                        ForEach([256, 128, 64, 32, 16], id: \.self) { Text("\($0)").tag($0) }
                    }
                    .labelsHidden()
                }
                HStack {
                    Text(model.t("png.dithering")).font(.caption)
                    Slider(value: number(\.png.dithering), in: 0...100, step: 10).tint(Brand.pink)
                }
                Stepper("\(model.t("png.level")): \(model.settings.png.level)", value: bind(\.png.level), in: 1...6)
                FieldTitle(text: model.t("webp.title")).padding(.top, 4)
                Stepper("\(model.t("webp.effort")): \(model.settings.webp.effort)", value: bind(\.webp.effort), in: 0...6)
                FieldTitle(text: model.t("avif.title")).padding(.top, 4)
                Stepper("\(model.t("avif.speed")): \(model.settings.avif.speed)", value: bind(\.avif.speed), in: 1...10)
                Text(model.t("avif.help")).font(.caption).foregroundStyle(.secondary)
                Button(model.t("settings.reset")) { model.resetSettings() }
                    .buttonStyle(SoftButtonStyle(height: 30))
            }
            .padding(.top, 8)
        }
        .tint(Brand.pink)
    }

    var saving: some View {
        section(model.t("settings.output")) {
            Text(model.t("output.location")).font(.caption)
            picker(bindPref(\.location), [("same", "location.same"), ("folder", "location.folder"), ("ask", "location.ask")])
            if model.prefs.location == "folder" {
                HStack {
                    Text(model.prefs.folder.map { URL(fileURLWithPath: $0).lastPathComponent } ?? model.t("location.none"))
                        .lineLimit(1).truncationMode(.middle).foregroundStyle(.secondary)
                    Spacer()
                    Button(model.t("location.choose")) { model.chooseSaveFolder() }.buttonStyle(SoftButtonStyle(height: 28))
                }
                Toggle(model.t("output.keepFolders"), isOn: bindPref(\.keepFolders))
            }
            Text(model.t("output.suffix")).font(.caption)
            TextField("-min", text: bindPref(\.suffix)).textFieldStyle(.roundedBorder)
            Text(model.t("output.existing")).font(.caption)
            Picker("", selection: bindPref(\.existing)) {
                Text(model.t("existing.number")).tag(ExistingPolicy.number)
                Text(model.t("existing.replace")).tag(ExistingPolicy.replace)
                Text(model.t("existing.skip")).tag(ExistingPolicy.skip)
            }
            .labelsHidden()
            Toggle(model.t("output.reveal"), isOn: bindPref(\.reveal))
        }
    }

    var language: some View {
        section(model.t("settings.language")) {
            Picker("", selection: bindPref(\.language)) {
                Text(model.t("language.system")).tag("system")
                Text("English").tag("en")
                Text("தமிழ்").tag("ta")
            }
            .labelsHidden()
        }
    }

    var about: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(model.t("about.engine", ["version": model.engine.version]))
            Text(model.t("about.license"))
        }
        .font(.caption2)
        .foregroundStyle(.tertiary)
    }
}

extension Color {
    init?(hex: String) {
        var s = hex.trimmingCharacters(in: .whitespaces)
        if s.hasPrefix("#") { s.removeFirst() }
        guard s.count == 6, let v = Int(s, radix: 16) else { return nil }
        self.init(red: Double((v >> 16) & 0xFF) / 255, green: Double((v >> 8) & 0xFF) / 255, blue: Double(v & 0xFF) / 255)
    }

    var hex: String {
        let c = NSColor(self).usingColorSpace(.sRGB) ?? .white
        let r = Int((c.redComponent * 255).rounded()), g = Int((c.greenComponent * 255).rounded()), b = Int((c.blueComponent * 255).rounded())
        return String(format: "#%02X%02X%02X", r, g, b)
    }
}
