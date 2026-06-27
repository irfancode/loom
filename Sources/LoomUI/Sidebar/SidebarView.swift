import SwiftUI
import LoomCore

public struct SidebarView: View {
    @Binding var pages: [LoomPage]
    @Binding var selectedPageId: String?
    var onSelect: (LoomPage) -> Void
    var onNewPage: () -> Void
    var onDelete: (String) -> Void
    @State private var searchText = ""

    public init(pages: Binding<[LoomPage]>, selectedPageId: Binding<String?>, onSelect: @escaping (LoomPage) -> Void, onNewPage: @escaping () -> Void, onDelete: @escaping (String) -> Void) {
        self._pages = pages
        self._selectedPageId = selectedPageId
        self.onSelect = onSelect
        self.onNewPage = onNewPage
        self.onDelete = onDelete
    }

    public var body: some View {
        VStack(spacing: 0) {
            searchBar
            pageList
        }
        .frame(minWidth: 220)
        .background(Color(nsColor: .controlBackgroundColor))
    }

    private var searchBar: some View {
        HStack {
            Image(systemName: "magnifyingglass")
                .foregroundColor(.secondary)
            TextField("Search pages...", text: $searchText)
                .textFieldStyle(.plain)
                .font(.subheadline)
        }
        .padding(8)
        .background(Color(nsColor: .searchFieldBackgroundColor))
        .cornerRadius(6)
        .padding(8)
    }

    private var pageList: some View {
        List(selection: $selectedPageId) {
            Section("Pages") {
                ForEach(filteredPages) { page in
                    SidebarPageRow(page: page)
                        .tag(page.id)
                        .onTapGesture { onSelect(page) }
                        .contextMenu {
                            Button("Delete", role: .destructive) { onDelete(page.id) }
                                .keyboardShortcut(.delete, modifiers: .command)
                        }
                }
            }
        }
        .listStyle(.sidebar)
        .scrollContentBackground(.hidden)
    }

    private var filteredPages: [LoomPage] {
        if searchText.isEmpty { return pages }
        return pages.filter {
            $0.title.localizedCaseInsensitiveContains(searchText)
        }
    }
}

struct SidebarPageRow: View {
    let page: LoomPage

    var body: some View {
        HStack(spacing: 8) {
            Image(systemName: iconForType(page.pageType))
                .foregroundColor(.accentColor)
                .frame(width: 16)

            Text(page.title.isEmpty ? "Untitled" : page.title)
                .lineLimit(1)
                .font(.subheadline)

            Spacer()

            Text(page.updatedAt, style: .relative)
                .font(.caption2)
                .foregroundColor(.secondary)
        }
        .padding(.vertical, 2)
    }

    private func iconForType(_ type: LoomPage.PageType) -> String {
        switch type {
        case .document: return "doc.text"
        case .database: return "cylinder"
        case .canvas: return "sketch"
        }
    }
}
