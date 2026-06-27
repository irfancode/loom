import SwiftUI
import LoomCore
import LoomEditor
import LoomUI

@main
struct LoomApp: App {
    @State private var appState = AppState()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environment(appState)
                .frame(minWidth: 900, minHeight: 600)
        }
        .windowStyle(.titleBar)
        .windowToolbarStyle(.unified)
        .commands {
            CommandGroup(replacing: .newItem) {
                Button("New Page") { appState.createNewPage() }
                    .keyboardShortcut("n", modifiers: .command)
                Button("Save") { appState.saveCurrentPage() }
                    .keyboardShortcut("s", modifiers: .command)
                Divider()
                Button("Undo") { appState.editorEngine.undo() }
                    .keyboardShortcut("z", modifiers: .command)
                Button("Redo") { appState.editorEngine.redo() }
                    .keyboardShortcut("z", modifiers: [.command, .shift])
            }
        }
        .onAppear {
            appState.initializeEngine()
        }
    }
}

@Observable
final class AppState {
    var pages: [LoomPage] = []
    var selectedPageId: String?
    var editorEngine = BlockEditorEngine()
    var contentView: ContentView?
    private(set) var isInitialized = false

    private let dataDir: String = {
        let home = FileManager.default.homeDirectoryForCurrentUser
        return home.appending(path: ".loom").path()
    }()

    func initializeEngine() {
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            guard let self else { return }
            LoomEngine.initialize(dataDir: self.dataDir)
            LoomEngine.open(dataDir: self.dataDir)

            // Create default welcome page
            let existingPages = self.loadPagesFromMemory()
            if existingPages.isEmpty {
                if let page = LoomEngine.createPage(title: "Welcome to Loom", type: "document") {
                    LoomEngine.updatePageContent(id: page.id, content: """
                    # Welcome to Loom

                    Your native macOS productivity workspace.

                    ## Getting Started
                    - Use **/** to open the command palette
                    - Press **⌘N** to create a new page
                    - Press **⌘S** to save

                    ## Features
                    - Local-first markdown storage
                    - Blazing fast search (ripgrep-powered Rust engine)
                    - Apple Silicon native performance
                    - Relational databases
                    - Infinite canvas whiteboard
                    - AI writing assistant

                    ## Need Help?
                    Start typing below to create content.
                    """)
                }
            }

            DispatchQueue.main.async {
                self.refreshPages()
                self.isInitialized = true
            }
        }
    }

    func refreshPages() {
        pages = loadPagesFromMemory()
    }

    func selectPage(_ page: LoomPage) {
        selectedPageId = page.id
        editorEngine.loadPage(page)
    }

    func createNewPage() {
        if let page = LoomEngine.createPage(title: "Untitled", type: "document", parentId: nil) {
            refreshPages()
            selectPage(page)
        }
    }

    func saveCurrentPage() {
        editorEngine.save()
        // Sync to disk as markdown
        if !editorEngine.pageId.isEmpty {
            editorEngine.pageId.withCString { _ in }
            // The Rust engine handles disk sync
        }
    }

    func deletePage(id: String) {
        if LoomEngine.getPage(id: id) != nil {
            // Mark content as deleted by clearing it
            LoomEngine.updatePageContent(id: id, content: "")
        }
        refreshPages()
        if selectedPageId == id {
            selectedPageId = nil
        }
    }

    private func loadPagesFromMemory() -> [LoomPage] {
        // For now, return an empty array - the Rust engine
        // handles persistence. This will be populated via FFI.
        []
    }
}
