import Foundation
import CLoomEngine

// MARK: - Swift API

public enum LoomEngine {
    public static func initialize(dataDir: String? = nil) -> Bool {
        if let dir = dataDir {
            let cstr = strdup(dir)
            defer { free(cstr) }
            return loom_init(cstr) != 0
        }
        return loom_init(nil) != 0
    }

    public static func open(dataDir: String) -> Bool {
        let cstr = strdup(dataDir)
        defer { free(cstr) }
        return loom_open(cstr) != 0
    }

    public static func createPage(title: String, type: String = "document", parentId: String? = nil) -> LoomPage? {
        let tCstr = strdup(title)!
        let tyCstr = strdup(type)!
        var result: UnsafeMutablePointer<CChar>?

        if let parent = parentId {
            let pCstr = strdup(parent)!
            result = loom_create_page(tCstr, tyCstr, pCstr)
            free(pCstr)
        } else {
            result = loom_create_page(tCstr, tyCstr, nil)
        }
        free(tCstr)
        free(tyCstr)

        guard let ptr = result else { return nil }
        defer { loom_free_string(ptr) }
        return decodeJSON(String(cString: ptr))
    }

    public static func getPage(id: String) -> LoomPage? {
        let cstr = strdup(id)!
        let result = loom_get_page(cstr)
        free(cstr)
        guard let ptr = result else { return nil }
        defer { loom_free_string(ptr) }
        let json = String(cString: ptr)
        guard json != "null" else { return nil }
        return decodeJSON(json)
    }

    @discardableResult
    public static func updatePageContent(id: String, content: String) -> Bool {
        let idCstr = strdup(id)!
        let cCstr = strdup(content)!
        let result = loom_update_page_content(idCstr, cCstr)
        free(idCstr)
        free(cCstr)
        return result != 0
    }

    public static func search(query: String, path: String? = nil) -> [SearchResult] {
        let qCstr = strdup(query)!
        var result: UnsafeMutablePointer<CChar>?
        if let p = path {
            let pCstr = strdup(p)!
            result = loom_search(qCstr, pCstr)
            free(pCstr)
        } else {
            result = loom_search(qCstr, nil)
        }
        free(qCstr)

        guard let ptr = result else { return [] }
        defer { loom_free_string(ptr) }
        let json = String(cString: ptr)
        return decodeJSON(json) ?? []
    }

    public static func close() {
        loom_close()
    }

    private static func decodeJSON<T: Decodable>(_ json: String) -> T? {
        guard let data = json.data(using: .utf8) else { return nil }
        return try? JSONDecoder().decode(T.self, from: data)
    }
}
