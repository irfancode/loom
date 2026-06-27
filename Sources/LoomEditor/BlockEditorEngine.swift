import Foundation
import Observation
import LoomCore

@Observable
public final class BlockEditorEngine {
    public var blocks: [Block] = []
    public var title: String = ""
    public var selectedBlockId: String?
    public var focusBlockId: String?
    public var pageId: String = ""
    public var isDirty: Bool = false

    private var undoStack: [[Block]] = []
    private var redoStack: [[Block]] = []
    private var lastEditTime: Date = .init()
    private let undoCoalescingInterval: TimeInterval = 0.3

    public init() {}

    public func loadPage(_ page: LoomPage) {
        pageId = page.id
        title = page.title
        blocks = parseBlocks(from: page.content)
        isDirty = false
        undoStack.removeAll()
        redoStack.removeAll()
    }

    public func insertBlock(_ type: BlockType, at index: Int? = nil, content: String = "") {
        pushUndo()
        let block = Block(type: type, content: content)
        let idx = index ?? blocks.count
        blocks.insert(block, at: min(idx, blocks.count))
        focusBlockId = block.id
        isDirty = true
    }

    public func updateBlock(id: String, content: String) {
        guard let idx = blocks.firstIndex(where: { $0.id == id }) else { return }
        let now = Date()
        if now.timeIntervalSince(lastEditTime) > undoCoalescingInterval {
            pushUndo()
        }
        lastEditTime = now

        var block = blocks[idx]
        block.content = content
        blocks[idx] = block
        isDirty = true
    }

    public func updateBlockType(id: String, type: BlockType) {
        pushUndo()
        guard let idx = blocks.firstIndex(where: { $0.id == id }) else { return }
        blocks[idx].type = type
        isDirty = true
    }

    public func deleteBlock(id: String) {
        pushUndo()
        blocks.removeAll { $0.id == id }
        isDirty = true
    }

    public func moveBlock(from source: IndexSet, to destination: Int) {
        pushUndo()
        guard let idx = source.first else { return }
        let block = blocks.remove(at: idx)
        let dest = destination > idx ? destination - 1 : destination
        blocks.insert(block, at: min(dest, blocks.count))
        isDirty = true
    }

    public func toggleTodo(id: String) {
        pushUndo()
        guard let idx = blocks.firstIndex(where: { $0.id == id }) else { return }
        blocks[idx].type = blocks[idx].type == .todo ? .todoDone : .todo
        isDirty = true
    }

    public func indentBlock(id: String) {
        pushUndo()
        guard let idx = blocks.firstIndex(where: { $0.id == id }), idx > 0 else { return }
        blocks[idx].level = min(blocks[idx].level + 1, 5)
        isDirty = true
    }

    public func outdentBlock(id: String) {
        pushUndo()
        guard let idx = blocks.firstIndex(where: { $0.id == id }), blocks[idx].level > 0 else { return }
        blocks[idx].level = max(blocks[idx].level - 1, 0)
        isDirty = true
    }

    public func serialize() -> String {
        blocks.map { block in
            let prefix: String
            switch block.type {
            case .heading1: prefix = "# "
            case .heading2: prefix = "## "
            case .heading3: prefix = "### "
            case .bullet: prefix = indent(block.level) + "- "
            case .numbered: prefix = indent(block.level) + "1. "
            case .todo: prefix = indent(block.level) + "- [ ] "
            case .todoDone: prefix = indent(block.level) + "- [x] "
            case .code: return indent(block.level) + "```\n" + block.content + "\n" + indent(block.level) + "```"
            case .quote: return indent(block.level) + "> " + block.content
            case .divider: return indent(block.level) + "---"
            case .text: return indent(block.level) + block.content
            case .callout: return indent(block.level) + "> **" + block.content + "**"
            case .toggle: return indent(block.level) + "<details>\n" + indent(block.level) + "<summary>" + block.content + "</summary>\n" + indent(block.level) + "</details>"
            case .image: return indent(block.level) + "![" + block.content + "]()"
            case .link: return indent(block.level) + "[" + block.content + "]()"
            }
            return prefix + block.content
        }
        .filter { !$0.isEmpty || $0 != "---" }
        .joined(separator: "\n\n")
    }

    public func save() {
        guard !pageId.isEmpty else { return }
        let content = serialize()
        LoomEngine.updatePageContent(id: pageId, content: content)
        isDirty = false
    }

    public func undo() {
        guard let prev = undoStack.popLast() else { return }
        redoStack.append(blocks)
        blocks = prev
        isDirty = true
    }

    public func redo() {
        guard let next = redoStack.popLast() else { return }
        undoStack.append(blocks)
        blocks = next
        isDirty = true
    }

    // MARK: - Private

    private func pushUndo() {
        undoStack.append(blocks)
        if undoStack.count > 50 {
            undoStack.removeFirst()
        }
        redoStack.removeAll()
    }

    private func indent(_ level: Int) -> String {
        String(repeating: "  ", count: level)
    }

    private func parseBlocks(from markdown: String) -> [Block] {
        var result: [Block] = []
        for line in markdown.components(separatedBy: .newlines) {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard !trimmed.isEmpty else { continue }

            let leading = line.prefix(while: { $0 == " " })
            let level = leading.count / 2

            if trimmed.hasPrefix("### ") {
                result.append(Block(type: .heading3, content: String(trimmed.dropFirst(4)), level: level))
            } else if trimmed.hasPrefix("## ") {
                result.append(Block(type: .heading2, content: String(trimmed.dropFirst(3)), level: level))
            } else if trimmed.hasPrefix("# ") {
                result.append(Block(type: .heading1, content: String(trimmed.dropFirst(2)), level: level))
            } else if trimmed.hasPrefix("- [x] ") {
                result.append(Block(type: .todoDone, content: String(trimmed.dropFirst(6)), level: level))
            } else if trimmed.hasPrefix("- [ ] ") {
                result.append(Block(type: .todo, content: String(trimmed.dropFirst(6)), level: level))
            } else if trimmed.hasPrefix("- ") {
                result.append(Block(type: .bullet, content: String(trimmed.dropFirst(2)), level: level))
            } else if trimmed.hasPrefix("---") {
                result.append(Block(type: .divider, level: level))
            } else if trimmed.hasPrefix("> ") {
                result.append(Block(type: .quote, content: String(trimmed.dropFirst(2)), level: level))
            } else if trimmed.hasPrefix("```") {
                result.append(Block(type: .code, content: "", level: level))
            } else {
                result.append(Block(type: .text, content: trimmed, level: level))
            }
        }
        return result
    }
}
