import SwiftUI
import LoomCore
import LoomEditor

public struct BlockEditorView: View {
    @Bindable var engine: BlockEditorEngine
    @State private var showingCommandPalette = false
    @FocusState private var isFocused: Bool

    public init(engine: BlockEditorEngine) {
        self.engine = engine
    }

    public var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 2) {
                titleField
                    .padding(.bottom, 8)

                LazyVStack(spacing: 2) {
                    ForEach(Array(engine.blocks.enumerated()), id: \.element.id) { index, block in
                        BlockView(engine: engine, block: block, index: index)
                            .id(block.id)
                            .transition(.opacity.combined(with: .move(edge: .top)))
                    }
                }

                emptyStateButton
            }
            .padding(.horizontal, 24)
            .padding(.vertical, 16)
            .frame(maxWidth: 720, alignment: .leading)
            .frame(maxWidth: .infinity, alignment: .center)
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .overlay(alignment: .bottomTrailing) {
            if engine.isDirty {
                HStack(spacing: 4) {
                    Image(systemName: "circle.fill")
                        .font(.system(size: 6))
                        .foregroundColor(.orange)
                    Text("Unsaved changes")
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                .padding(8)
                .background(.ultraThinMaterial)
                .cornerRadius(8)
                .padding()
            }
        }
        .onAppear { isFocused = true }
        .sheet(isPresented: $showingCommandPalette) {
            CommandPaletteView(engine: engine)
        }
    }

    private var titleField: some View {
        TextField("Untitled", text: Binding(
            get: { engine.title },
            set: { engine.title = $0; engine.isDirty = true }
        ))
        .font(.system(size: 32, weight: .bold))
        .textFieldStyle(.plain)
        .focused($isFocused)
    }

    private var emptyStateButton: some View {
        Button(action: { engine.insertBlock(.text) }) {
            HStack(spacing: 8) {
                Image(systemName: "plus.circle")
                    .foregroundColor(.secondary)
                Text("Click to add a block, or type / for commands")
                    .font(.subheadline)
                    .foregroundColor(.secondary)
            }
            .padding(.vertical, 12)
            .padding(.horizontal, 8)
            .frame(maxWidth: .infinity, alignment: .leading)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
    }
}
