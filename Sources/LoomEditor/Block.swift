import Foundation
import LoomCore

public struct Block: Identifiable, Hashable, Sendable {
    public var id: String
    public var type: BlockType
    public var content: String
    public var level: Int
    public var children: [Block]

    public init(id: String = UUID().uuidString, type: BlockType, content: String = "", level: Int = 0, children: [Block] = []) {
        self.id = id
        self.type = type
        self.content = content
        self.level = level
        self.children = children
    }
}

public enum BlockType: String, CaseIterable, Sendable {
    case text
    case heading1
    case heading2
    case heading3
    case bullet
    case numbered
    case todo
    case todoDone
    case code
    case quote
    case divider
    case callout
    case toggle
    case image
    case link

    public var displayName: String {
        switch self {
        case .text: "Text"
        case .heading1: "Heading 1"
        case .heading2: "Heading 2"
        case .heading3: "Heading 3"
        case .bullet: "Bullet List"
        case .numbered: "Numbered List"
        case .todo: "To-do"
        case .todoDone: "Done"
        case .code: "Code"
        case .quote: "Quote"
        case .divider: "Divider"
        case .callout: "Callout"
        case .toggle: "Toggle"
        case .image: "Image"
        case .link: "Link"
        }
    }

    public var icon: String {
        switch self {
        case .text: "text.alignleft"
        case .heading1: "h1"
        case .heading2: "h2"
        case .heading3: "h3"
        case .bullet: "list.bullet"
        case .numbered: "list.number"
        case .todo: "checkmark.circle"
        case .todoDone: "checkmark.circle.fill"
        case .code: "chevron.left.forwardslash.chevron.right"
        case .quote: "quote.bubble"
        case .divider: "minus"
        case .callout: "bell"
        case .toggle: "chevron.right.circle"
        case .image: "photo"
        case .link: "link"
        }
    }
}

public extension Block {
    func toLoomBlock() -> LoomBlock {
        let typeMap: [BlockType: LoomBlock.BlockType] = [
            .text: .text,
            .heading1: .heading1,
            .heading2: .heading2,
            .heading3: .heading3,
            .bullet: .bullet,
            .numbered: .numbered,
            .todo: .todo,
            .todoDone: .todoDone,
            .code: .code,
            .quote: .quote,
            .divider: .divider,
            .callout: .callout,
            .toggle: .toggle,
            .image: .image,
            .link: .link,
        ]
        return LoomBlock(
            id: id,
            type: typeMap[type] ?? .text,
            content: content,
            level: level,
            children: children.map { $0.toLoomBlock() }
        )
    }

    static func fromLoomBlock(_ lb: LoomBlock) -> Block {
        let typeMap: [LoomBlock.BlockType: BlockType] = [
            .text: .text,
            .heading1: .heading1,
            .heading2: .heading2,
            .heading3: .heading3,
            .bullet: .bullet,
            .numbered: .numbered,
            .todo: .todo,
            .todoDone: .todoDone,
            .code: .code,
            .quote: .quote,
            .divider: .divider,
            .callout: .callout,
            .toggle: .toggle,
            .image: .image,
            .link: .link,
        ]
        return Block(
            id: lb.id,
            type: typeMap[lb.type] ?? .text,
            content: lb.content,
            level: lb.level,
            children: lb.children.map { fromLoomBlock($0) }
        )
    }
}
