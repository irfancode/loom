import SwiftUI
import LoomCore
import LoomEditor
import LoomUI

struct ContentView: View {
    @Environment(AppState.self) private var appState
    @State private var selectedTab: Tab = .editor

    enum Tab: String, CaseIterable {
        case editor = "Editor"
        case database = "Database"
        case canvas = "Canvas"

        var icon: String {
            switch self {
            case .editor: "doc.text"
            case .database: "cylinder"
            case .canvas: "sketch"
            }
        }
    }

    var body: some View {
        NavigationSplitView {
            SidebarView(
                pages: Bindable(appState).pages,
                selectedPageId: Bindable(appState).selectedPageId,
                onSelect: { appState.selectPage($0) },
                onNewPage: { appState.createNewPage() },
                onDelete: { appState.deletePage(id: $0) }
            )
            .toolbar {
                ToolbarItem {
                    Button(action: { appState.createNewPage() }) {
                        Label("New Page", systemImage: "square.and.pencil")
                    }
                }
            }
        } detail: {
            if let _ = appState.selectedPageId {
                VStack(spacing: 0) {
                    tabBar
                    Divider()
                    selectedView
                }
            } else {
                welcomeView
            }
        }
        .navigationTitle(appState.editorEngine.title.isEmpty ? "Loom" : appState.editorEngine.title)
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.willTerminateNotification)) { _ in
            appState.saveCurrentPage()
            LoomEngine.close()
        }
    }

    private var tabBar: some View {
        HStack(spacing: 0) {
            ForEach(Tab.allCases, id: \.self) { tab in
                Button(action: { selectedTab = tab }) {
                    HStack(spacing: 4) {
                        Image(systemName: tab.icon)
                        Text(tab.rawValue)
                            .font(.caption)
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 6)
                    .background(selectedTab == tab ? Color.accentColor.opacity(0.1) : .clear)
                    .cornerRadius(6)
                }
                .buttonStyle(.plain)
            }
            Spacer()
        }
        .padding(4)
        .background(Color(nsColor: .controlBackgroundColor))
    }

    @ViewBuilder
    private var selectedView: some View {
        switch selectedTab {
        case .editor:
            BlockEditorView(engine: appState.editorEngine)
        case .database:
            if let page = LoomEngine.getPage(id: appState.selectedPageId ?? "") {
                DatabaseView(page: page)
            }
        case .canvas:
            CanvasView(title: appState.editorEngine.title)
        }
    }

    private var welcomeView: some View {
        VStack(spacing: 16) {
            Image(systemName: "square.3.layers.3d")
                .font(.system(size: 48))
                .foregroundColor(.accentColor)

            Text("Welcome to Loom")
                .font(.largeTitle)
                .fontWeight(.bold)

            Text("Your native macOS productivity workspace.\nSelect a page from the sidebar or create a new one.")
                .multilineTextAlignment(.center)
                .foregroundColor(.secondary)

            Button(action: { appState.createNewPage() }) {
                Label("Create New Page", systemImage: "plus")
            }
            .buttonStyle(.borderedProminent)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
