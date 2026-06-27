import SwiftUI
import LoomEditor

public struct BlockView: View {
    @Bindable var engine: BlockEditorEngine
    let block: Block
    let index: Int
    @State private var isHovering = false

    public init(engine: BlockEditorEngine, block: Block, index: Int) {
        self.engine = engine
        self.block = block
        self.index = index
    }

    public var body: some View {
        HStack(spacing: 4) {
            dragHandle
            blockIcon
            editorContent
                .frame(maxWidth: .infinity, alignment: .leading)
            typeIndicator
            addButton
        }
        .padding(.vertical, 2)
        .padding(.leading, CGFloat(block.level * 20))
        .background(isHovering ? Color(nsColor: .selectedTextBackgroundColor).opacity(0.15) : .clear)
        .cornerRadius(4)
        .onHover { isHovering = $0 }
        .contextMenu { blockContextMenu }
    }

    @ViewBuilder
    private var dragHandle: some View {
        if isHovering {
            Image(systemName: "line.horizontal.3")
                .font(.caption2)
                .foregroundColor(.secondary)
                .frame(width: 16)
        } else {
            Color.clear.frame(width: 16)
        }
    }

    @ViewBuilder
    private var blockIcon: some View {
        switch block.type {
        case .todo, .todoDone:
            Button(action: { engine.toggleTodo(id: block.id) }) {
                Image(systemName: block.type == .todo
                    ? "circle"
                    : "checkmark.circle.fill")
                    .foregroundColor(block.type == .todoDone ? .green : .secondary)
                    .font(.system(size: 14))
            }
            .buttonStyle(.plain)
        case .bullet:
            Circle()
                .fill(.secondary)
                .frame(width: 6, height: 6)
                .padding(.horizontal, 5)
        case .numbered:
            Text("\(index + 1).")
                .font(.caption)
                .foregroundColor(.secondary)
                .frame(width: 20, alignment: .trailing)
        case .divider:
            EmptyView()
        default:
            Color.clear.frame(width: 20)
        }
    }

    @ViewBuilder
    private var editorContent: some View {
        switch block.type {
        case .heading1:
            TextField("Heading 1", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .font(.largeTitle)
            .fontWeight(.bold)
            .textFieldStyle(.plain)

        case .heading2:
            TextField("Heading 2", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .font(.title)
            .fontWeight(.semibold)
            .textFieldStyle(.plain)

        case .heading3:
            TextField("Heading 3", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .font(.title3)
            .fontWeight(.medium)
            .textFieldStyle(.plain)

        case .code:
            TextEditor(text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .font(.system(.body, design: .monospaced))
            .frame(minHeight: 60)
            .padding(8)
            .background(Color(nsColor: .textBackgroundColor))
            .cornerRadius(6)

        case .quote:
            TextField("Quote", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .textFieldStyle(.plain)
            .padding(.leading, 8)
            .overlay(
                Rectangle()
                    .fill(.secondary)
                    .frame(width: 3)
                    .opacity(0.3),
                alignment: .leading
            )

        case .divider:
            Divider()
                .padding(.vertical, 4)

        case .text:
            TextField("Type '/' for commands...", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .textFieldStyle(.plain)

        default:
            TextField("Content", text: Binding(
                get: { block.content },
                set: { engine.updateBlock(id: block.id, content: $0) }
            ))
            .textFieldStyle(.plain)
        }
    }

    @ViewBuilder
    private var typeIndicator: some View {
        if isHovering {
            Menu {
                ForEach(BlockType.allCases, id: \.self) { type in
                    Button(action: { engine.updateBlockType(id: block.id, type: type) }) {
                        Label(type.displayName, systemImage: type.icon)
                    }
                }
            } label: {
                Image(systemName: block.type.icon)
                    .font(.caption2)
                    .foregroundColor(.secondary)
            }
            .menuStyle(.borderlessButton)
            .frame(width: 20)
        }
    }

    @ViewBuilder
    private var addButton: some View {
        if isHovering {
            Button(action: { engine.insertBlock(.text, at: index + 1) }) {
                Image(systemName: "plus.circle.fill")
                    .font(.caption)
                    .foregroundColor(.secondary)
            }
            .buttonStyle(.plain)
        }
    }

    @ViewBuilder
    private var blockContextMenu: some View {
        Section("Convert to") {
            ForEach(BlockType.allCases, id: \.self) { type in
                Button(type.displayName) { engine.updateBlockType(id: block.id, type: type) }
            }
        }
        Divider()
        Button("Delete Block") { engine.deleteBlock(id: block.id) }
            .keyboardShortcut(.backspace, modifiers: .command)
        Button("Duplicate") {
            let newBlock = Block(type: block.type, content: block.content, level: block.level)
            engine.blocks.insert(newBlock, at: index + 1)
        }
        .keyboardShortcut("d", modifiers: .command)
        Divider()
        Button("Indent") { engine.indentBlock(id: block.id) }
            .keyboardShortcut(.tab, modifiers: [])
        Button("Outdent") { engine.outdentBlock(id: block.id) }
            .keyboardShortcut(.tab, modifiers: .shift)
    }
}
