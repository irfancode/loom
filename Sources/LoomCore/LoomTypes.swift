import Foundation

public struct LoomPage: Codable, Identifiable, Sendable {
    public var id: String
    public var title: String
    public var content: String
    public var createdAt: Date
    public var updatedAt: Date
    public var parentId: String?
    public var icon: String?
    public var pageType: PageType

    public init(id: String, title: String, content: String, createdAt: Date, updatedAt: Date, parentId: String? = nil, icon: String? = nil, pageType: PageType = .document) {
        self.id = id
        self.title = title
        self.content = content
        self.createdAt = createdAt
        self.updatedAt = updatedAt
        self.parentId = parentId
        self.icon = icon
        self.pageType = pageType
    }

    enum CodingKeys: String, CodingKey {
        case id, title, content, parentId, icon, pageType
        case createdAt = "created_at"
        case updatedAt = "updated_at"
    }

    public enum PageType: String, Codable, Sendable {
        case document, database, canvas
    }
}

public struct LoomBlock: Identifiable, Codable, Sendable {
    public var id: String
    public var type: BlockType
    public var content: String
    public var level: Int
    public var children: [LoomBlock]

    public init(id: String = UUID().uuidString, type: BlockType, content: String = "", level: Int = 0, children: [LoomBlock] = []) {
        self.id = id
        self.type = type
        self.content = content
        self.level = level
        self.children = children
    }

    public enum BlockType: String, Codable, Sendable {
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
    }
}

public struct SearchResult: Codable, Identifiable, Sendable {
    public var id: String { "\(path):\(lineNumber)" }
    public var path: String
    public var lineNumber: Int
    public var line: String
    public var matchStart: Int
    public var matchEnd: Int

    enum CodingKeys: String, CodingKey {
        case path, line
        case lineNumber = "line_number"
        case matchStart = "match_start"
        case matchEnd = "match_end"
    }
}
