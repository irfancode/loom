import SwiftUI
import LoomEditor

public struct CommandPaletteView: View {
    @Bindable var engine: BlockEditorEngine
    @State private var searchText = ""
    @Environment(\.dismiss) private var dismiss

    private let commands: [(key: String, title: String, icon: String, type: BlockType)] = [
        ("text", "Text", "text.alignleft", .text),
        ("h1", "Heading 1", "h1", .heading1),
        ("h2", "Heading 2", "h2", .heading2),
        ("h3", "Heading 3", "h3", .heading3),
        ("bullet", "Bullet List", "list.bullet", .bullet),
        ("num", "Numbered List", "list.number", .numbered),
        ("todo", "To-do", "checkmark.circle", .todo),
        ("code", "Code", "chevron.left.forwardslash.chevron.right", .code),
        ("quote", "Quote", "quote.bubble", .quote),
        ("divider", "Divider", "minus", .divider),
        ("callout", "Callout", "bell", .callout),
        ("toggle", "Toggle", "chevron.right.circle", .toggle),
    ]

    public init(engine: BlockEditorEngine) {
        self.engine = engine
    }

    public var body: some View {
        VStack(spacing: 0) {
            HStack {
                Image(systemName: "command")
                    .foregroundColor(.secondary)
                TextField("Search commands...", text: $searchText)
                    .textFieldStyle(.plain)
                    .font(.title3)
            }
            .padding()
            .background(Color(nsColor: .controlBackgroundColor))

            Divider()

            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(filteredCommands, id: \.key) { cmd in
                        Button(action: {
                            let idx = engine.focusBlockId.flatMap { id in
                                engine.blocks.firstIndex(where: { $0.id == id })
                            }
                            engine.insertBlock(cmd.type, at: (idx ?? -1) + 1)
                            dismiss()
                        }) {
                            HStack(spacing: 12) {
                                Image(systemName: cmd.icon)
                                    .frame(width: 24)
                                    .foregroundColor(.accentColor)
                                Text(cmd.title)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                            }
                            .padding(.horizontal, 16)
                            .padding(.vertical, 10)
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
            .frame(height: 300)
        }
        .frame(width: 360)
        .background(Color(nsColor: .windowBackgroundColor))
        .cornerRadius(12)
        .overlay(
            RoundedRectangle(cornerRadius: 12)
                .stroke(Color.secondary.opacity(0.2), lineWidth: 1)
        )
    }

    private var filteredCommands: [(key: String, title: String, icon: String, type: BlockType)] {
        if searchText.isEmpty { return commands }
        return commands.filter {
            $0.title.localizedCaseInsensitiveContains(searchText) ||
            $0.key.localizedCaseInsensitiveContains(searchText)
        }
    }
}
